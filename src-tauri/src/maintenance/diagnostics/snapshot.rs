//! Read DB + committed WAL from a stable, private copy. SQLite never opens the source.
use super::{inspect, read_bounded, Result};
use crate::gateway::storage::{atomic_private, private_dir};
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};
#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    identity: (u64, u64, i64, i64),
}
fn stamp(path: &Path) -> Result<Option<Stamp>> {
    let m = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("无法读取会话索引元数据".into()),
    };
    if !m.is_file() || m.file_type().is_symlink() {
        return Err("会话索引或 WAL 不是普通文件".into());
    }
    #[cfg(unix)]
    let identity = {
        use std::os::unix::fs::MetadataExt;
        (m.dev(), m.ino(), m.ctime(), m.ctime_nsec())
    };
    #[cfg(not(unix))]
    let identity = (0, 0, 0, 0);
    Ok(Some(Stamp {
        len: m.len(),
        modified: m.modified().ok(),
        identity,
    }))
}
type DatabaseVersion = (Option<Stamp>, Option<Stamp>);
type Observed = std::collections::BTreeMap<PathBuf, std::rc::Rc<ObservedCopy>>;
#[derive(Default)]
struct RepairDatabases {
    digests: std::collections::BTreeMap<PathBuf, (DatabaseVersion, String)>,
    copies: Observed,
}
fn versioned(version: &DatabaseVersion) -> bool {
    cfg!(unix)
        && version.0.is_some()
        && [&version.0, &version.1]
            .into_iter()
            .all(|s| s.as_ref().is_none_or(|s| s.modified.is_some()))
}
fn version(path: &Path) -> Result<DatabaseVersion> {
    Ok((
        stamp(path)?,
        stamp(&PathBuf::from(format!("{}-wal", path.display())))?,
    ))
}
thread_local! {
    static REPAIR_DATABASES: std::cell::RefCell<Option<RepairDatabases>> = const { std::cell::RefCell::new(None) };
}
pub(super) fn with_repair_databases<T>(f: impl FnOnce() -> T) -> T {
    struct Reset(Option<RepairDatabases>);
    impl Drop for Reset {
        fn drop(&mut self) {
            REPAIR_DATABASES.set(self.0.take());
        }
    }
    let _reset = Reset(REPAIR_DATABASES.replace(Some(RepairDatabases::default())));
    f()
}
pub(super) fn repair_active() -> bool {
    REPAIR_DATABASES.with_borrow(Option::is_some)
}
fn cached_digest(path: &Path, version: &DatabaseVersion) -> Option<String> {
    REPAIR_DATABASES.with_borrow(|cache| {
        let (prior, value) = cache.as_ref()?.digests.get(path)?;
        (prior == version).then(|| value.clone())
    })
}
/// Project simulations use the same raw DB/WAL copy policy outside observation
/// scopes. A normalized observation copy cannot stand in for this baseline.
pub(super) fn project_baseline(path: &Path) -> Option<String> {
    if !repair_active() || atelier_maintenance_core::threads::observation::active() {
        return None;
    }
    cached_digest(path, &version(path).ok()?)
}
/// Key the digest to the version actually copied by the successful snapshot
/// attempt. A writable projection may only consult this *before* its first SQL.
pub(super) fn with_database_baseline<T>(
    path: &Path,
    readback: bool,
    mut read: impl FnMut(&rusqlite::Connection, String) -> Result<T>,
) -> Result<T> {
    let (result, version, digest) = with_versioned_snapshot(
        path,
        |_, connection, version| {
            let cached = if readback {
                None
            } else {
                cached_digest(path, version)
            };
            let digest = match cached {
                Some(value) => value,
                None => super::native_orphans::logical_database_digest(connection)?,
            };
            let result = read(connection, digest.clone())?;
            Ok((result, version.clone(), digest))
        },
        || {},
    )?;
    if versioned(&version) {
        REPAIR_DATABASES.with_borrow_mut(|cache| {
            if let Some(cache) = cache {
                cache.digests.insert(path.into(), (version, digest));
            }
        });
    }
    Ok(result)
}
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Self> {
        let p = std::env::temp_dir().join(format!("atelier-diagnostic-{}", uuid::Uuid::new_v4()));
        private_dir(&p)?;
        Ok(Self(p))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct ObservedCopy {
    _scratch: Scratch,
    path: PathBuf,
    source_stamp: DatabaseVersion,
    private_stamp: Option<DatabaseVersion>,
}
thread_local! {
    static OBSERVED: std::cell::RefCell<Option<Observed>> = const { std::cell::RefCell::new(None) };
    static LIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Full diagnostic reads share streaming summaries, bounded to 4 GiB per operation.
pub(super) fn with_full_observation<T>(ctx: &super::Context, read: impl FnOnce() -> Result<T>) -> Result<T> {
    use atelier_maintenance_core::threads::observation;
    if observation::active() { return with_observation(read); }
    observation::with_full_scope(&[ctx.home.join("sessions"), ctx.home.join("archived_sessions")], 4 * 1024 * 1024 * 1024, || with_observation(read))?
}
/// The read-only report runs while Codex is in use: it keeps appending to the active
/// rollout and committing to the thread index. Rollouts that only grew are accepted
/// (bounded to their stamped length), and the index is read from the consistent copy
/// taken once, without failing because the live source moved on afterwards.
/// Repair previews use `with_full_observation`, which stays strict.
pub(super) fn with_report_observation<T>(ctx: &super::Context, read: impl FnOnce() -> Result<T>) -> Result<T> {
    use atelier_maintenance_core::threads::observation;
    if observation::active() { return with_observation(read); }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            LIVE.with(|l| l.set(false));
        }
    }
    observation::with_full_scope(&[ctx.home.join("sessions"), ctx.home.join("archived_sessions")], 4 * 1024 * 1024 * 1024, || {
        observation::tolerate_live_appends();
        LIVE.with(|l| l.set(true));
        let _reset = Reset;
        with_observation(read)
    })?
}
fn live() -> bool {
    LIVE.with(|l| l.get())
}
/// Read-only phase only. Mutable planning projections still use independent copies.
pub(super) fn with_observation<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    let owner = OBSERVED.with(|s| {
        let mut s = s.borrow_mut();
        if s.is_some() {
            false
        } else {
            *s = Some(Default::default());
            true
        }
    });
    struct Guard(bool);
    impl Drop for Guard {
        fn drop(&mut self) {
            if self.0 {
                OBSERVED.with(|s| *s.borrow_mut() = None);
            }
        }
    }
    let _guard = Guard(owner);
    atelier_maintenance_core::threads::observation::with_scope(|| {
        let result = read()?;
        atelier_maintenance_core::threads::observation::validate()?;
        OBSERVED.with(|s| -> Result<()> {
            if live() {
                return Ok(());
            }
            if let Some(copies) = s.borrow().as_ref() {
                for (source, copy) in copies {
                    if copy.source_stamp
                        != (
                            stamp(source)?,
                            stamp(&PathBuf::from(format!("{}-wal", source.display())))?,
                        )
                    {
                        return Err("会话索引在本轮观察期间变化；请重新检测".into());
                    }
                }
            }
            Ok(())
        })?;
        Ok(result)
    })
}
/// Only the immutable, WAL-folded read copy can cross observation scopes.
/// Every writable simulation and every producer readback still gets a fresh copy.
fn observed_copy(path: &Path, before: &DatabaseVersion) -> Result<std::rc::Rc<ObservedCopy>> {
    if let Some(copy) =
        REPAIR_DATABASES.with_borrow(|batch| batch.as_ref()?.copies.get(path).cloned())
    {
        if &copy.source_stamp == before
            && copy
                .private_stamp
                .as_ref()
                .is_some_and(|expected| version(&copy.path).as_ref() == Ok(expected))
        {
            return Ok(copy);
        }
    }
    let (scratch, copy, source_stamp) = with_versioned_snapshot(
        path,
        |_, connection, source| {
            let scratch = Scratch::new()?;
            let copy = scratch.0.join("observed.sqlite");
            connection
                .execute("VACUUM INTO ?1", [copy.to_string_lossy().as_ref()])
                .map_err(|_| "无法建立本轮会话观察快照")?;
            Ok((scratch, copy, source.clone()))
        },
        || {},
    )?;
    let private_stamp = version(&copy).ok().filter(versioned);
    let observed = std::rc::Rc::new(ObservedCopy {
        _scratch: scratch,
        path: copy,
        source_stamp,
        private_stamp,
    });
    if versioned(&observed.source_stamp) && observed.private_stamp.is_some() {
        REPAIR_DATABASES.with_borrow_mut(|batch| {
            if let Some(batch) = batch {
                batch.copies.insert(path.into(), observed.clone());
            }
        });
    }
    Ok(observed)
}
pub(super) fn with_observed_path<T>(
    path: &Path,
    mut read: impl FnMut(&Path, &rusqlite::Connection) -> Result<T>,
) -> Result<T> {
    if !OBSERVED.with(|s| s.borrow().is_some()) {
        return with_snapshot_path(path, read);
    }
    let before = version(path)?;
    let existing = OBSERVED.with_borrow(|scope| scope.as_ref()?.get(path).cloned());
    let observed = match existing {
        Some(copy) => copy,
        None => {
            let copy = observed_copy(path, &before)?;
            OBSERVED.with_borrow_mut(|scope| {
                scope.as_mut().unwrap().insert(path.into(), copy.clone());
            });
            copy
        }
    };
    if before != observed.source_stamp && !live() {
        return Err("会话索引在本轮观察期间变化；请重新检测".into());
    }
    let copy = observed.path.clone();
    let connection = inspect::open_db(&copy, false)?;
    let result = read(&copy, &connection);
    if !live()
        && before
            != (
                stamp(path)?,
                stamp(&PathBuf::from(format!("{}-wal", path.display())))?,
            )
    {
        return Err("会话索引在本轮观察期间变化；请重新检测".into());
    }
    result
}
pub(super) fn read_rows(path: &Path) -> Result<Vec<inspect::Row>> {
    with_connection(path, inspect::rows)
}
pub(super) fn with_connection<T>(
    path: &Path,
    read: impl FnMut(&rusqlite::Connection) -> Result<T>,
) -> Result<T> {
    let mut read = read;
    with_snapshot_hook(path, |_, connection| read(connection), || {})
}
#[cfg(test)]
fn read_rows_with_hook(path: &Path, after_copy: impl FnMut()) -> Result<Vec<inspect::Row>> {
    read_with_hook(path, inspect::rows, after_copy)
}
/// The private path remains valid only during this callback. Source SQLite is never opened.
pub(super) fn with_snapshot_path<T>(
    path: &Path,
    read: impl FnMut(&Path, &rusqlite::Connection) -> Result<T>,
) -> Result<T> {
    with_snapshot_hook(path, read, || {})
}
/// Keep all copies alive for one verification, including committed WAL data.
/// Core verification may open SQLite connections; none of them receive source paths.
pub(super) fn with_verification_paths<T>(
    paths: &atelier_maintenance_core::router_verification::VerificationPaths,
    mut read: impl FnMut(&atelier_maintenance_core::router_verification::VerificationPaths) -> Result<T>,
) -> Result<T> {
    with_observation(|| with_verification_paths_observed(paths, &mut read))
}
fn with_verification_paths_observed<T>(
    paths: &atelier_maintenance_core::router_verification::VerificationPaths,
    read: &mut impl FnMut(
        &atelier_maintenance_core::router_verification::VerificationPaths,
    ) -> Result<T>,
) -> Result<T> {
    fn next<T>(
        paths: &atelier_maintenance_core::router_verification::VerificationPaths,
        copies: &mut Vec<PathBuf>,
        read: &mut impl FnMut(
            &atelier_maintenance_core::router_verification::VerificationPaths,
        ) -> Result<T>,
    ) -> Result<T> {
        let n = copies.len();
        if n == paths.databases.len() {
            let mut projected = paths.clone();
            projected.databases = copies.clone();
            return read(&projected);
        }
        with_observed_path(&paths.databases[n], |copy, _| {
            copies.push(copy.to_path_buf());
            let result = next(paths, copies, read);
            copies.pop();
            result
        })
    }
    next(paths, &mut Vec::new(), &mut |projected| {
        let result = read(projected);
        // Replace private paths in errors at the wrapper boundary, not in data.
        result.map_err(|mut error| {
            for (copy, source) in projected.databases.iter().zip(&paths.databases) {
                error = error.replace(
                    copy.to_string_lossy().as_ref(),
                    source.to_string_lossy().as_ref(),
                );
            }
            error
        })
    })
}

#[cfg(test)]
fn read_with_hook<T>(
    path: &Path,
    mut read: impl FnMut(&rusqlite::Connection) -> Result<T>,
    after_copy: impl FnMut(),
) -> Result<T> {
    with_snapshot_hook(path, |_, connection| read(connection), after_copy)
}
#[cfg(test)]
thread_local! {
    static SNAPSHOT_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
pub(super) fn take_snapshot_count() -> usize {
    SNAPSHOT_COUNT.with(|count| count.replace(0))
}
// Hook is internal and no-op in production; tests exercise repeated external writes deterministically.
fn with_snapshot_hook<T>(
    path: &Path,
    mut read: impl FnMut(&Path, &rusqlite::Connection) -> Result<T>,
    after_copy: impl FnMut(),
) -> Result<T> {
    with_versioned_snapshot(path, |p, c, _| read(p, c), after_copy)
}
fn with_versioned_snapshot<T>(
    path: &Path,
    mut read: impl FnMut(&Path, &rusqlite::Connection, &DatabaseVersion) -> Result<T>,
    mut after_copy: impl FnMut(),
) -> Result<T> {
    let wal = PathBuf::from(format!("{}-wal", path.display()));
    for _ in 0..2 {
        let before = (stamp(path)?, stamp(&wal)?);
        if before.0.is_none() {
            return Err("会话索引不存在".into());
        }
        let scratch = Scratch::new()?;
        #[cfg(test)]
        SNAPSHOT_COUNT.with(|count| count.set(count.get() + 1));
        let db = scratch.0.join("snapshot.sqlite");
        let copy = (|| -> Result<()> {
            atomic_private(&db, &read_bounded(path, 128 * 1024 * 1024)?)?;
            if before.1.as_ref().is_some_and(|s| s.len > 0) {
                let bytes = read_bounded(&wal, 64 * 1024 * 1024)?;
                // 运行中的 Codex 会让 WAL 代次重置或尾部未提交。此时丢弃 WAL 副本、
                // 仅读主库即可，不把这种正常竞争报成故障。
                if super::wal::validate_relaxed(&bytes)? == super::wal::WalStatus::Usable {
                    atomic_private(&scratch.0.join("snapshot.sqlite-wal"), &bytes)?;
                }
            }
            Ok(())
        })();
        after_copy();
        if before != (stamp(path)?, stamp(&wal)?) {
            continue;
        }
        copy?;
        let result = (|| -> Result<T> {
            let connection = inspect::open_db(&db, true)?;
            let health: String = connection
                .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
                .map_err(|_| "会话索引快照校验失败")?;
            if health != "ok" {
                return Err("会话索引快照结构无效；未返回不完整统计".into());
            }
            read(&db, &connection, &before)
        })();
        if before != (stamp(path)?, stamp(&wal)?) {
            continue;
        }
        return result;
    }
    Err("会话索引持续被外部更新，两次快照均不稳定；请稍后重新检测".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    #[test]
    fn reads_committed_wal_without_changing_source_files() {
        let temp = Scratch::new().unwrap();
        let p = temp.0.join("source.sqlite");
        let conn = Connection::open(&p).unwrap();
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE threads(id TEXT,model_provider TEXT,model TEXT,rollout_path TEXT); PRAGMA wal_checkpoint(TRUNCATE); INSERT INTO threads VALUES('wal-thread','openai','fixture','sessions/wal.jsonl');").unwrap();
        let before_db = fs::read(&p).unwrap();
        let wp = temp.0.join("source.sqlite-wal");
        let sp = temp.0.join("source.sqlite-shm");
        let before_wal = fs::read(&wp).unwrap();
        let before_shm = fs::read(&sp).unwrap();
        let rows = read_rows(&p).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "wal-thread");
        assert_eq!(fs::read(&p).unwrap(), before_db);
        assert_eq!(fs::read(wp).unwrap(), before_wal);
        assert_eq!(fs::read(sp).unwrap(), before_shm);
    }
    #[test]
    fn concurrent_source_changes_retry_then_report_unknown() {
        let temp = Scratch::new().unwrap();
        let p = temp.0.join("source.sqlite");
        let conn = Connection::open(&p).unwrap();
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE threads(id TEXT,model_provider TEXT,model TEXT,rollout_path TEXT);").unwrap();
        let mut calls = 0;
        let result = read_rows_with_hook(&p, || {
            calls += 1;
            conn.execute(
                "INSERT INTO threads VALUES(?1,'openai','','')",
                [format!("thread-{calls}")],
            )
            .unwrap();
        });
        assert_eq!(calls, 2);
        assert!(result.unwrap_err().contains("持续被外部更新"));
    }
    #[test]
    fn observation_rejects_late_wal_changes_and_new_round_reads_commits() {
        let temp = Scratch::new().unwrap();
        let path = temp.0.join("source.sqlite");
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE sample(value INTEGER); INSERT INTO sample VALUES(1);").unwrap();
        let count = |_: &Path, connection: &Connection| -> Result<i64> {
            connection
                .query_row("SELECT COUNT(*) FROM sample", [], |r| r.get(0))
                .map_err(|e| e.to_string())
        };
        take_snapshot_count();
        let result = with_observation(|| {
            assert_eq!(with_observed_path(&path, count)?, 1);
            assert_eq!(with_observed_path(&path, count)?, 1);
            writer.execute("INSERT INTO sample VALUES(2)", []).unwrap();
            Ok(())
        });
        assert!(result.unwrap_err().contains("观察期间变化"));
        assert_eq!(take_snapshot_count(), 1);
        assert_eq!(
            with_observation(|| with_observed_path(&path, count)).unwrap(),
            2
        );
        assert_eq!(take_snapshot_count(), 1);
    }
    #[test]
    fn observation_rejects_db_and_wal_changes_at_each_boundary() {
        for mode in ["DELETE", "WAL"] {
            for boundary in ["cached", "callback", "scope"] {
                let temp = Scratch::new().unwrap();
                // Stability checks must not depend on a .sqlite extension.
                let path = temp.0.join("source.db");
                let writer = Connection::open(&path).unwrap();
                writer.execute_batch(&format!(
                    "PRAGMA journal_mode={mode}; PRAGMA wal_autocheckpoint=0; CREATE TABLE sample(value INTEGER); INSERT INTO sample VALUES(1);"
                )).unwrap();
                let mutate = || {
                    writer.execute("INSERT INTO sample VALUES(2)", []).unwrap();
                };
                let result = with_observation(|| {
                    with_observed_path(&path, |_, connection| {
                        let count: i64 = connection
                            .query_row("SELECT COUNT(*) FROM sample", [], |r| r.get(0))
                            .unwrap();
                        assert_eq!(count, 1);
                        if boundary == "callback" {
                            mutate();
                        }
                        Ok(())
                    })?;
                    if boundary == "callback" {
                        panic!("callback mutation was accepted");
                    }
                    mutate();
                    if boundary == "cached" {
                        with_observed_path(&path, |_, _| {
                            panic!("stale cached observation was reused")
                        })?;
                    }
                    Ok(())
                });
                assert!(
                    result.unwrap_err().contains("观察期间变化"),
                    "{mode}/{boundary}"
                );
                // A rejected scope must not leave a stale private copy in the next round.
                let count = with_observation(|| {
                    with_observed_path(&path, |_, connection| {
                        connection
                            .query_row("SELECT COUNT(*) FROM sample", [], |r| r.get::<_, i64>(0))
                            .map_err(|e| e.to_string())
                    })
                })
                .unwrap();
                assert_eq!(count, 2);
            }
        }
    }
    #[test]
    fn transient_source_change_retries_with_a_fresh_snapshot() {
        let temp = Scratch::new().unwrap();
        let path = temp.0.join("source.db");
        let writer = Connection::open(&path).unwrap();
        writer
            .execute_batch("CREATE TABLE sample(value INTEGER); INSERT INTO sample VALUES(1);")
            .unwrap();
        let mut attempts = 0;
        take_snapshot_count();
        let count = read_with_hook(
            &path,
            |connection| {
                connection
                    .query_row("SELECT COUNT(*) FROM sample", [], |r| r.get::<_, i64>(0))
                    .map_err(|e| e.to_string())
            },
            || {
                attempts += 1;
                if attempts == 1 {
                    writer.execute("INSERT INTO sample VALUES(2)", []).unwrap();
                }
            },
        )
        .unwrap();
        assert_eq!(count, 2);
        assert_eq!(attempts, 2);
        assert_eq!(take_snapshot_count(), 2);
    }
    #[test]
    fn invalid_wal_is_not_silently_ignored() {
        let temp = Scratch::new().unwrap();
        let p = temp.0.join("source.sqlite");
        let conn = Connection::open(&p).unwrap();
        conn.execute_batch("CREATE TABLE threads(id TEXT,rollout_path TEXT)")
            .unwrap();
        drop(conn);
        fs::write(temp.0.join("source.sqlite-wal"), vec![0; 64]).unwrap();
        assert!(read_rows(&p).unwrap_err().contains("WAL"));
    }
}

#[cfg(test)]
#[test]
fn database_baselines_require_matching_db_and_wal_and_always_reread_after_writes() {
    use super::native_orphans::FRESH_DIGESTS;
    let tmp = Scratch::new().unwrap();
    let db = tmp.0.join("state.sqlite");
    let wal = tmp.0.join("state.sqlite-wal");
    let c = rusqlite::Connection::open(&db).unwrap();
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;
        CREATE TABLE rows(value TEXT); INSERT INTO rows VALUES('first'); PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
    let read = |force| with_database_baseline(&db, force, |_, digest| Ok(digest)).unwrap();
    let restore_time = |path: &Path, before: &fs::Metadata| {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(before.modified().unwrap())
            .unwrap();
        let after = fs::metadata(path).unwrap();
        assert_eq!(
            (before.len(), before.modified().unwrap()),
            (after.len(), after.modified().unwrap())
        );
    };
    with_repair_databases(|| {
        FRESH_DIGESTS.set(0);
        let initial = read(false);
        assert_eq!(initial, read(false));
        assert_eq!(FRESH_DIGESTS.get(), 1);
        assert_eq!(initial, read(true));
        assert_eq!(FRESH_DIGESTS.get(), 2);
        let main = fs::metadata(&db).unwrap();
        c.execute_batch("UPDATE rows SET value='other'; PRAGMA wal_checkpoint(TRUNCATE);")
            .unwrap();
        restore_time(&db, &main);
        let changed = read(false);
        assert_ne!(initial, changed);
        assert_eq!(FRESH_DIGESTS.get(), 3);
        c.execute_batch("UPDATE rows SET value='third';").unwrap();
        let pending = read(false);
        assert_ne!(pending, changed);
        let before = fs::metadata(&wal).unwrap();
        // Replace the WAL by a distinct, valid single-commit WAL from the same schema.
        let alt = tmp.0.join("other.sqlite");
        fs::copy(&db, &alt).unwrap();
        let other = rusqlite::Connection::open(&alt).unwrap();
        other
            .execute_batch("PRAGMA wal_autocheckpoint=0; UPDATE rows SET value='final';")
            .unwrap();
        let bytes = fs::read(tmp.0.join("other.sqlite-wal")).unwrap();
        let original = fs::read(&wal).unwrap();
        fs::write(&wal, bytes).unwrap();
        restore_time(&wal, &before);
        let replaced = read(false);
        assert_ne!(pending, replaced);
        assert_eq!(FRESH_DIGESTS.get(), 5);
        assert_eq!(read(true), replaced);
        assert_eq!(FRESH_DIGESTS.get(), 6);
        fs::write(&wal, original).unwrap();
    });
}

#[cfg(test)]
#[test]
fn repeated_reports_reuse_read_only_copy_but_reject_changed_db_and_private_copy() {
    let tmp = Scratch::new().unwrap();
    let db = tmp.0.join("state.sqlite");
    let c = rusqlite::Connection::open(&db).unwrap();
    c.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES('before')")
        .unwrap();
    let read = || {
        with_observation(|| {
            with_observed_path(&db, |copy, connection| {
                let value = connection
                    .query_row("SELECT x FROM t", [], |row| row.get::<_, String>(0))
                    .unwrap();
                Ok((copy.to_owned(), value))
            })
        })
        .unwrap()
    };
    with_repair_databases(|| {
        take_snapshot_count();
        let first = read();
        assert_eq!(first, read());
        assert_eq!(take_snapshot_count(), 1);
        let before = fs::metadata(&db).unwrap();
        c.execute_batch("UPDATE t SET x='after!'").unwrap();
        fs::File::options()
            .write(true)
            .open(&db)
            .unwrap()
            .set_modified(before.modified().unwrap())
            .unwrap();
        assert_eq!(before.len(), fs::metadata(&db).unwrap().len());
        let after = read();
        assert_eq!(after.1, "after!");
        assert_ne!(first.0, after.0);
        fs::write(&after.0, b"modified private copy").unwrap();
        assert_eq!(read().1, "after!");
        assert_eq!(take_snapshot_count(), 2);
    });
}

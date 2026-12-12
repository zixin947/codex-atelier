//! Native old-layout cleanup, staged through Atelier's reviewed backup transaction.
use super::*;
use atelier_maintenance_core::state_db::{self as native, Assessment, LocalFs, RelocationContext};
use native::RelocationFs;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Read};

fn context(ctx: &Context, config: &toml::Value) -> Result<RelocationContext> {
    let text = toml::to_string(config).map_err(err)?;
    let configured = native::configured_sqlite_home(
        Some(&text),
        ctx.sqlite_home_env.as_deref(),
        ctx.working_directory.as_deref(),
    );
    let fallback = ctx.home.join("sqlite");
    let directory = configured.as_deref().unwrap_or(&fallback);
    let active = native::highest_state_db(directory)
        .or_else(|| {
            configured
                .is_none()
                .then(|| native::highest_state_db(&ctx.home))
                .flatten()
        })
        .unwrap_or_else(|| directory.join("state_5.sqlite"));
    Ok(RelocationContext {
        codex_home: ctx.home.clone(),
        configured_sqlite_home: configured,
        active_database: active,
        relay_root: ctx.app_root.join("maintenance"),
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_string()
}

/// run_diagnostics_with_mode @0x10037e464 C:4858-5230. The backup path in the OldRoot detail
/// names Atelier's own backup root instead of the original relay/state-db-backups/.
pub(super) fn inspect(ctx: &Context, config: &toml::Value) -> Result<DiagnosticItem> {
    let context = context(ctx, config)?;
    let ok = (
        "ok",
        "线程数据库位置正常".to_string(),
        String::new(),
        false,
    );
    let (status, label, detail, fixable) = match native::assess(&LocalFs, &context) {
        Assessment::ActiveOutsideSqlite => {
            let others = native::list_state_dbs_in(&LocalFs, &ctx.home.join("sqlite"))
                .into_iter()
                .filter(|p| *p != context.active_database)
                .collect::<Vec<_>>();
            if others.is_empty() {
                ok
            } else {
                (
                    "warning",
                    format!("sqlite/ 子目录留有 {} 本非当前线程数据库", others.len()),
                    format!(
                        "当前活库是根目录的 {}；`sqlite/` 子目录下另有 {}。这通常是旧版 Codex 迁移后留下的废弃库，Codex 不会再读它，删除或保留都不影响当前线程。但请注意：它的线程记录仍会被「线程缺历史文件」「provider 未收敛」等检查计入，可能让那些检查报出与当前线程无关的条目。旧版工具不会自动处理这个方向——仅凭路径无法排除「该库刚被迁走」的可能，删错会真丢线程。",
                        file_name(&context.active_database),
                        others.iter().map(|p| file_name(p)).collect::<Vec<_>>().join("、")
                    ),
                    false,
                )
            }
        }
        Assessment::NoRootDatabases => ok,
        Assessment::UnconfirmedConfiguration => {
            if native::list_state_dbs_in(&LocalFs, &ctx.home).is_empty() {
                ok
            } else {
                (
                    "warning",
                    "检测到双布局线程数据库".to_string(),
                    "Codex 未通过 sqlite_home 明确当前数据库目录，旧版工具将保留两处数据库，避免在锁竞争或版本切换期间误删仍在使用的线程库。".to_string(),
                    false,
                )
            }
        }
        Assessment::OldRoot { databases } => (
            "warning",
            format!("检测到 {} 个旧版线程数据库残留", databases.len()),
            format!(
                "当前活库已确认在 sqlite/ 子目录，根目录残留旧库（{}）不再使用。残留旧库不会影响当前线程，但排查时易被误读成过期数据。修复将停止 Codex、备份后删除旧库（备份在 maintenance/state-db-backups/）。",
                databases.iter().map(|p| file_name(p)).collect::<Vec<_>>().join(", ")
            ),
            true,
        ),
    };
    Ok(DiagnosticItem {
        id: "state_db_relocation".into(),
        group: "runtime".into(),
        label,
        status: status.into(),
        detail,
        fixable,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Deletion {
    pub path: PathBuf,
    pub sha256: String,
    pub length: u64,
}

/// Database cleanup streams content; it must not inherit rollout text limits.
fn fingerprint(path: &Path) -> Result<Deletion> {
    let metadata = std::fs::metadata(path).map_err(err)?;
    if !metadata.is_file() {
        return Err("旧库相关文件不是普通文件，未删除".into());
    }
    let mut input = std::fs::File::open(path).map_err(err)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut length = 0;
    loop {
        let n = input.read(&mut buffer).map_err(err)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        length += n as u64;
    }
    let after = std::fs::metadata(path).map_err(err)?;
    if length != metadata.len()
        || length != after.len()
        || metadata.modified().ok() != after.modified().ok()
    {
        return Err("旧库相关文件在读取期间变化，请重新预览".into());
    }
    Ok(Deletion {
        path: path.to_owned(),
        sha256: format!("{:x}", hash.finalize()),
        length,
    })
}

pub(super) fn plan(ctx: &Context, config: &toml::Value) -> Result<Vec<Deletion>> {
    let context = context(ctx, config)?;
    if !matches!(
        native::assess(&LocalFs, &context),
        Assessment::OldRoot { .. }
    ) {
        return Err("数据库布局已变化，不能清理根目录旧库，请重新检测".into());
    }
    native::planned_old_files(&LocalFs, &context)
        .into_iter()
        .map(|path| fingerprint(&path))
        .collect()
}

pub(super) fn validate(ctx: &Context, config: &toml::Value, expected: &[Deletion]) -> Result<()> {
    let current = plan(ctx, config)?;
    let paths = |files: &[Deletion]| {
        files
            .iter()
            .map(|p| (p.path.clone(), p.clone()))
            .collect::<BTreeMap<_, _>>()
    };
    if paths(&current) != paths(expected) {
        return Err("旧库及 WAL/SHM 清理范围已被外部更新，请重新预览".into());
    }
    Ok(())
}

struct GuardedFs<'a>(&'a [Deletion]);
impl GuardedFs<'_> {
    fn verify(&self, path: &Path) -> std::io::Result<&Deletion> {
        let expected = self
            .0
            .iter()
            .find(|p| p.path == path)
            .ok_or_else(|| std::io::Error::other("unplanned database file"))?;
        if fingerprint(path).map_err(std::io::Error::other)? != *expected {
            return Err(std::io::Error::other("database file changed after preview"));
        }
        Ok(expected)
    }
}
impl RelocationFs for GuardedFs<'_> {
    fn read_dir(&self, p: &Path) -> std::io::Result<Vec<PathBuf>> {
        LocalFs.read_dir(p)
    }
    fn is_file(&self, p: &Path) -> bool {
        LocalFs.is_file(p)
    }
    fn metadata(&self, p: &Path) -> std::io::Result<()> {
        LocalFs.metadata(p)
    }
    fn create_dir_all(&self, p: &Path) -> std::io::Result<()> {
        crate::gateway::storage::private_dir(p).map_err(std::io::Error::other)
    }
    fn copy(&self, source: &Path, destination: &Path) -> std::io::Result<()> {
        let expected = self.verify(source)?;
        std::fs::copy(source, destination)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(destination, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::File::open(destination)?.sync_all()?;
        let copied = fingerprint(destination).map_err(std::io::Error::other)?;
        if copied.length != expected.length || copied.sha256 != expected.sha256 {
            return Err(std::io::Error::other("database backup verification failed"));
        }
        Ok(())
    }
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        self.verify(path)?;
        std::fs::remove_file(path)
    }
}

pub(super) fn apply(
    ctx: &Context,
    config: &toml::Value,
    expected: &[Deletion],
    backup: &Path,
    seconds: u64,
) -> Result<native::RelocationResult> {
    validate(ctx, config, expected)?;
    let mut paths = context(ctx, config)?;
    paths.relay_root = backup.to_owned();
    Ok(native::fix_state_db_relocation(
        &GuardedFs(expected),
        &paths,
        seconds,
    ))
}

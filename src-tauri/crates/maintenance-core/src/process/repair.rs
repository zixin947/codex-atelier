//! Repair fencing is scoped to the actual Desktop process tree and target databases.
//! The independent manual process tool has its own legacy preview contract.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

const MAIN: &str = "/Applications/ChatGPT.app/Contents/MacOS/ChatGPT";

#[derive(Debug, Default)]
pub struct RepairStopPreview {
    pub targets: Vec<ProcessEntry>,
    pub external_holders: Vec<ProcessEntry>,
}

impl RepairStopPreview {
    pub fn checked_targets(self) -> Result<Vec<ProcessEntry>, ProcessError> {
        if self.external_holders.is_empty() {
            Ok(self.targets)
        } else {
            Err(ProcessError::ExternalWriters(self.external_holders))
        }
    }
}

fn probe_error(operation: &'static str) -> ProcessError {
    ProcessError::Command {
        operation,
        detail: "无法完整核实目标线程库持有者，请重新检测".into(),
    }
}

// Match the active database selected in each of the Manager's input directories.
// A WAL/SHM may survive the removal of the main file during a checkpoint.
fn target_files(r: &impl Runner, ctx: &ProcessContext) -> Result<Vec<PathBuf>, ProcessError> {
    let mut files = vec![];
    for root in state_db_roots(r, ctx) {
        let entries = match r.read_dir(&root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
            Err(_) => return Err(probe_error("lsof")),
        };
        let db = entries
            .into_iter()
            .filter(|p| p.parent() == Some(root.as_path()) && r.is_file(p))
            .filter_map(|p| state_db_version(&p).map(|n| (n, p)))
            .max_by_key(|(n, _)| *n)
            .map(|(_, p)| p);
        for db in [Some(root.join("state_5.sqlite")), db]
            .into_iter()
            .flatten()
            .collect::<BTreeSet<_>>()
        {
            for suffix in ["", "-wal", "-shm"] {
                let mut name = db.as_os_str().to_owned();
                name.push(suffix);
                let path = PathBuf::from(name);
                if r.exists(&path) {
                    files.push(path);
                }
            }
        }
    }
    Ok(files)
}

fn holder_pids(r: &impl Runner, ctx: &ProcessContext) -> Result<BTreeSet<u32>, ProcessError> {
    let mut paths = target_files(r, ctx)?;
    for attempt in 0..2 {
        if paths.is_empty() {
            return Ok(BTreeSet::new());
        }
        let result = r
            .output(&Operation::DbHolders(paths.clone()))
            .map_err(|_| probe_error("lsof"))?;
        let ids = stdout(&result)
            .lines()
            .map(|line| line.trim().parse::<u32>().map_err(|_| probe_error("lsof")))
            .collect::<Result<BTreeSet<_>, _>>()?;
        // lsof -t returns status 1 without diagnostics for an empty result.
        // A disappearing sidecar is a normal race. Never swallow a probe error.
        if !result.success && !result.stderr.is_empty() {
            let current = target_files(r, ctx)?;
            if attempt == 0 && paths != current {
                paths = current;
                continue;
            }
            return Err(probe_error("lsof"));
        }
        return Ok(ids);
    }
    Err(probe_error("lsof"))
}

type ProcessTable = BTreeMap<u32, (u32, String)>;
fn process_table(r: &impl Runner) -> Result<ProcessTable, ProcessError> {
    let result = checked_output(r, &Operation::ProcessTree, "ps")?;
    let mut table = BTreeMap::new();
    for line in stdout(&result)
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        let (pid, tail) = line
            .trim_start()
            .split_once(char::is_whitespace)
            .ok_or_else(|| probe_error("ps"))?;
        let (ppid, executable) = tail
            .trim_start()
            .split_once(char::is_whitespace)
            .ok_or_else(|| probe_error("ps"))?;
        let pid = pid.parse().map_err(|_| probe_error("ps"))?;
        let ppid = ppid.parse().map_err(|_| probe_error("ps"))?;
        table.insert(pid, (ppid, executable.trim().to_owned()));
    }
    Ok(table)
}

#[derive(Default, Debug)]
pub(super) struct DesktopTree {
    // Retain observed descendants during shutdown even after adoption by launchd.
    previous: BTreeMap<u32, String>,
}
impl DesktopTree {
    fn observe(&mut self, table: &ProcessTable, own: u32) {
        self.previous
            .retain(|pid, exe| table.get(pid).is_some_and(|(_, current)| exe == current));
        for (&pid, (_, exe)) in table {
            if exe == MAIN && pid != own {
                self.previous.insert(pid, exe.clone());
            }
        }
        loop {
            let n = self.previous.len();
            for (&pid, (parent, exe)) in table {
                if pid != own && self.previous.contains_key(parent) {
                    self.previous.entry(pid).or_insert_with(|| exe.clone());
                }
            }
            if self.previous.len() == n {
                break;
            }
        }
    }

    pub(super) fn inspect(
        &mut self,
        r: &impl Runner,
        ctx: &ProcessContext,
    ) -> Result<RepairStopPreview, ProcessError> {
        let mut holders = holder_pids(r, ctx)?;
        let table = process_table(r)?;
        // An already tracked child may exit between lsof and ps during a graceful quit.
        holders.retain(|pid| table.contains_key(pid) || !self.previous.contains_key(pid));
        self.observe(&table, r.process_id());
        let targets = self
            .previous
            .iter()
            .map(|(&pid, exe)| ProcessEntry {
                pid,
                command: exe.clone(),
            })
            .collect();
        let external_holders = holders
            .into_iter()
            .filter(|pid| *pid != r.process_id() && !self.previous.contains_key(pid))
            .map(|pid| ProcessEntry {
                pid,
                command: table
                    .get(&pid)
                    .map(|(_, exe)| exe.clone())
                    .unwrap_or_else(|| "进程已退出或路径不可用".into()),
            })
            .collect();
        Ok(RepairStopPreview {
            targets,
            external_holders,
        })
    }
}

pub fn preview_repair_stop(
    r: &impl Runner,
    ctx: &ProcessContext,
) -> Result<RepairStopPreview, ProcessError> {
    DesktopTree::default().inspect(r, ctx)
}
pub fn repair_desktop_running(r: &impl Runner) -> Result<bool, ProcessError> {
    Ok(process_table(r)?.values().any(|(_, exe)| exe == MAIN))
}
pub(super) fn has_main(writers: &[ProcessEntry]) -> bool {
    writers.iter().any(|p| p.command == MAIN)
}
pub fn require_repair_quiet(r: &impl Runner, ctx: &ProcessContext) -> Result<(), ProcessError> {
    let targets = preview_repair_stop(r, ctx)?.checked_targets()?;
    if targets.is_empty() {
        Ok(())
    } else {
        Err(quiet_timeout(r, ctx, targets, None))
    }
}

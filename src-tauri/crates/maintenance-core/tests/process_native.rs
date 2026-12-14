#[path = "../src/process.rs"]
mod process;
use process::*;
use std::path::Path;
#[test]
fn executable_match_requires_boundary() {
    let p = Path::new("/Applications/Codex.app/Contents/MacOS/Codex");
    assert!(command_runs_executable(
        "/Applications/Codex.app/Contents/MacOS/Codex",
        p
    ));
    assert!(command_runs_executable(
        "/Applications/Codex.app/Contents/MacOS/Codex --type=renderer",
        p
    ));
    assert!(command_runs_executable(
        "/Applications/Codex.app/Contents/MacOS/Codex\u{2003}arg",
        p
    ));
    assert!(!command_runs_executable(
        "/Applications/Codex.app/Contents/MacOS/Codex-other",
        p
    ));
    assert!(!command_runs_executable(
        "sh -c /Applications/Codex.app/Contents/MacOS/Codex",
        p
    ));
}
#[test]
fn ide_extension_rule_keeps_native_substring_behavior() {
    assert!(is_openai_ide_extension_writer_path(
        "C:\\Users\\Synthetic\\.vscode\\extensions\\OpenAI.ChatGPT-1.0\\bin\\codex.exe"
    ));
    assert!(is_openai_ide_extension_writer_path(
        "/synthetic/extensions/openai.chatgpt-extra/cli"
    ));
    assert!(!is_openai_ide_extension_writer_path(
        "/synthetic/extensions/other.chatgpt/bin/codex"
    ));
    assert_eq!(extract_process_name("/synthetic/bin/codex --arg"), "codex");
}

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    io,
    path::PathBuf,
    time::Duration,
};
#[derive(Default)]
struct Fake {
    time: Cell<Duration>,
    frames: RefCell<Vec<(Duration, String)>>,
    killed: RefCell<Vec<u32>>,
    calls: RefCell<Vec<Operation>>,
    files: BTreeMap<PathBuf, String>,
    dirs: BTreeMap<PathBuf, Vec<PathBuf>>,
    holders: BTreeMap<u32, String>,
    parents: BTreeMap<u32, u32>,
    held_path: Option<PathBuf>,
    quit_removes: Cell<bool>,
    ps_fails: Cell<bool>,
    quit_fails: Cell<bool>,
    open_fails_at: Cell<usize>,
    open_count: Cell<usize>,
    bundle: Option<PathBuf>,
    discovered: Vec<PathBuf>,
    launch_after: Option<Duration>,
}
impl Fake {
    fn with_processes(text: &str) -> Self {
        Self {
            frames: RefCell::new(vec![(Duration::ZERO, text.into())]),
            ..Self::default()
        }
    }
    fn hold(&mut self, pid: u32, path: PathBuf) {
        self.files.insert(path.clone(), String::new());
        self.held_path = Some(path);
        self.holders.insert(pid, "/usr/local/bin/codex".into());
    }
    fn with_desktop() -> Self {
        let mut f = Self::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
        f.install_bundle();
        f
    }
    fn quit_count(&self) -> usize {
        self.calls
            .borrow()
            .iter()
            .filter(|op| **op == Operation::QuitApp)
            .count()
    }
    fn processes(&self) -> String {
        self.frames
            .borrow()
            .iter()
            .filter(|(t, _)| *t <= self.time.get())
            .last()
            .map(|(_, s)| s.clone())
            .unwrap_or_default()
    }
    fn install_bundle(&mut self) {
        let b = PathBuf::from("/Applications/ChatGPT.app");
        self.files
            .insert(b.join("Contents/MacOS/ChatGPT"), String::new());
        self.bundle = Some(b)
    }
    fn output_text(success: bool, text: String) -> io::Result<CommandOutput> {
        Ok(CommandOutput {
            success,
            stdout: text.into_bytes(),
            stderr: if success {
                vec![]
            } else {
                b"synthetic failure".to_vec()
            },
        })
    }
}
impl Runner for Fake {
    fn output(&self, op: &Operation) -> io::Result<CommandOutput> {
        self.calls.borrow_mut().push(op.clone());
        match op {
            Operation::ProcessTree => {
                let table = self
                    .processes()
                    .lines()
                    .filter_map(|l| l.split_once(' '))
                    .map(|(pid, exe)| {
                        let parent = self
                            .parents
                            .get(&pid.parse::<u32>().unwrap())
                            .copied()
                            .unwrap_or(1);
                        format!("{pid} {parent} {exe}")
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                Self::output_text(!self.ps_fails.get(), table)
            }
            Operation::Processes => {
                let mut p = self.processes();
                if self
                    .launch_after
                    .is_some_and(|after| self.time.get() >= after)
                {
                    p.push_str("\n501 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT")
                }
                Self::output_text(!self.ps_fails.get(), p)
            }
            Operation::CommandForPid(pid) => Self::output_text(
                self.holders.contains_key(pid),
                self.holders.get(pid).cloned().unwrap_or_default(),
            ),
            Operation::FindBundles => Self::output_text(
                true,
                self.discovered
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            Operation::BundleValue { bundle, field } => Self::output_text(
                self.bundle.as_ref() == Some(bundle),
                match field {
                    BundleField::Identifier => "com.openai.codex",
                    BundleField::Executable => "ChatGPT",
                }
                .into(),
            ),
            Operation::IsAppRunning => Self::output_text(true, "false".into()),
            Operation::QuitApp => {
                if self.quit_removes.get() && !self.quit_fails.get() {
                    let remaining = self
                        .processes()
                        .lines()
                        .filter(|line| !line.contains("/ChatGPT.app/Contents/"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    self.frames.borrow_mut().push((self.time.get(), remaining));
                }
                Self::output_text(!self.quit_fails.get(), String::new())
            }
            Operation::OpenBundle(_) => {
                self.open_count.set(self.open_count.get() + 1);
                Self::output_text(
                    self.open_fails_at.get() != self.open_count.get(),
                    String::new(),
                )
            }
            Operation::DbHolders(paths) if self.held_path.is_some() => {
                let found = self
                    .held_path
                    .as_ref()
                    .is_some_and(|path| paths.contains(path));
                Self::output_text(
                    true,
                    if found {
                        self.holders
                            .keys()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join("\n")
                    } else {
                        String::new()
                    },
                )
            }
            Operation::DbHolders(_) => Self::output_text(
                false,
                self.holders
                    .keys()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
        }
    }
    fn signal_kill(&self, pid: u32) -> io::Result<()> {
        self.killed.borrow_mut().push(pid);
        panic!("graceful shutdown attempted to signal PID {pid}")
    }
    fn exists(&self, p: &Path) -> bool {
        self.files.contains_key(p)
    }
    fn is_file(&self, p: &Path) -> bool {
        self.files.contains_key(p)
    }
    fn read_text(&self, p: &Path) -> io::Result<String> {
        self.files
            .get(p)
            .cloned()
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
    fn read_dir(&self, p: &Path) -> io::Result<Vec<PathBuf>> {
        self.dirs
            .get(p)
            .cloned()
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
    fn process_id(&self) -> u32 {
        999
    }
    fn now(&self) -> Duration {
        self.time.get()
    }
    fn sleep(&self, d: Duration) {
        self.time.set(self.time.get() + d)
    }
}
fn ctx() -> ProcessContext {
    ProcessContext::new(
        PathBuf::from("/synthetic/codex"),
        Some(PathBuf::from("/synthetic/user")),
    )
}
fn p(pid: u32) -> ProcessEntry {
    ProcessEntry {
        pid,
        command: "codex".into(),
    }
}
#[test]
fn classifier_preserves_cli_origins_and_desktop_precedence() {
    for command in [
        "codex --version",
        "/opt/homebrew/bin/codex",
        "/usr/local/bin/codex",
        "/synthetic/.local/bin/codex",
        "node /usr/local/lib/node_modules/@openai/codex/bin/codex.js",
        "/synthetic/extensions/openai.chatgpt-1/bin/codex",
    ] {
        assert_eq!(
            classify_macos_codex_writer(command),
            WriterClass::ExternalCli,
            "{command}"
        )
    }
    for command in [
        "/synthetic/codex",
        "/synthetic/codex-nightly",
        "node /synthetic/codex.js",
        "/synthetic/.vscode/extensions/vendor/bin/codex",
    ] {
        assert_eq!(
            classify_macos_codex_writer(command),
            WriterClass::Other,
            "{command}"
        )
    }
    assert_eq!(
        classify_macos_codex_writer("/Applications/ChatGPT.app/Contents/Resources/bin/codex"),
        WriterClass::Desktop
    );
    assert_eq!(
        classify_macos_codex_writer("/Applications/Codex.app/Contents/MacOS/Codex"),
        WriterClass::Other
    );
}
#[test]
fn protected_rules_and_bundle_ownership_do_not_expand_names() {
    let main = Path::new("/synthetic/ChatGPT.app/Contents/MacOS/ChatGPT");
    for command in [
        "/synthetic/.vscode/extensions/vendor/bin/codex",
        "/synthetic/.codex/computer-use/bin/codex",
        "/Applications/Codex Computer Use.app/bin/codex",
        "/Applications/AiMaMi.app/codex",
        "/synthetic/extensions/openai.chatgpt-1/bin/codex",
        "/Applications/ChatGPT.app/Contents/Frameworks/crashpad_handler",
    ] {
        assert!(is_protected_process_command(command), "{command}");
        assert!(!is_codex_related_command_with_main(command, Some(main)))
    }
    assert!(is_codex_related_command_with_main(
        "/synthetic/ChatGPT.app/Contents/Frameworks/helper",
        Some(main)
    ));
    assert!(!is_codex_related_command_with_main(
        "/synthetic/ChatGPT.app-other/Contents/Frameworks/helper",
        Some(main)
    ));
    assert!(is_codex_related_command_with_main(
        "node /synthetic/codex-nightly",
        None
    ));
    assert!(!is_codex_related_command_with_main(
        "node /synthetic/codex_extra",
        None
    ));
    assert!(is_codex_related_command_with_main("codex_extra", None));
    assert!(!is_codex_related_command_with_main("sh -c codex", None));
}
#[test]
fn fixed_commands_have_no_shell_interpolation() {
    assert_eq!(
        Operation::Processes.argv(),
        (
            "ps",
            vec!["-ax".into(), "-o".into(), "pid=,command=".into()]
        )
    );
    let op = Operation::OpenBundle(PathBuf::from("/synthetic/$(touch evil); ChatGPT.app"));
    assert_eq!(op.argv().0, "/usr/bin/open");
    assert_eq!(op.argv().1.len(), 1);
    assert_eq!(Operation::QuitApp.argv().0, "/usr/bin/osascript");
    assert!(Operation::QuitApp.argv().1[1]
        .to_string_lossy()
        .contains("tell application id \"com.openai.codex\" to quit"));
}
#[test]
fn database_candidates_validate_u32_sort_descending_then_path() {
    let mut f = Fake::default();
    let c = ctx();
    let paths = [
        "state_2.sqlite",
        "state_10.sqlite",
        "state_+10.sqlite",
        "state_4294967296.sqlite",
        "state_no.sqlite",
        "state_3.sqlite-wal",
    ]
    .map(|s| c.codex_home.join(s));
    for p in &paths {
        f.files.insert(p.clone(), String::new());
    }
    f.dirs.insert(c.codex_home.clone(), paths.into());
    assert_eq!(
        runtime_state_db_candidates(&f, &c)
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["state_+10.sqlite", "state_10.sqlite", "state_2.sqlite"]
    );
}
#[test]
fn configured_sqlite_home_is_exclusive_and_cwd_relative() {
    let mut f = Fake::default();
    let mut c = ctx();
    c.cwd = Some("/synthetic/work".into());
    c.sqlite_home_env = Some("/synthetic/env".into());
    f.files.insert(
        c.codex_home.join("config.toml"),
        "sqlite_home=' db '\n".into(),
    );
    let p = PathBuf::from("/synthetic/work/db/state_4.sqlite");
    f.files.insert(p.clone(), String::new());
    f.dirs.insert("/synthetic/work/db".into(), vec![p.clone()]);
    assert_eq!(runtime_state_db_candidates(&f, &c), vec![p]);
}
#[test]
fn holder_probe_keeps_nonzero_lsof_stdout_and_excludes_self() {
    let mut f = Fake::default();
    let db = PathBuf::from("/synthetic/state_1.sqlite");
    f.files.insert(db.clone(), String::new());
    f.files
        .insert("/synthetic/state_1.sqlite-wal".into(), String::new());
    f.holders.insert(55, "/synthetic/editor".into());
    f.holders.insert(999, "self".into());
    assert_eq!(
        db_holders_for(&f, &db),
        vec![ProcessEntry {
            pid: 55,
            command: "/synthetic/editor".into()
        }]
    );
    let op = f
        .calls
        .borrow()
        .iter()
        .find(|op| matches!(op, Operation::DbHolders(_)))
        .unwrap()
        .clone();
    assert_eq!(
        op.argv().1,
        vec![
            "-t".into(),
            "--".into(),
            db.into_os_string(),
            "/synthetic/state_1.sqlite-wal".into()
        ]
    );
}
#[test]
fn force_policy_kills_external_cli_but_protects_ide() {
    let f = Fake::with_processes(
        "111 codex --arg\n222 /synthetic/.vscode/extensions/openai.chatgpt/bin/codex\n999 codex",
    );
    let preview = preview_stop(&f, &ctx(), ProcessPolicy::ForceCloseAll).unwrap();
    assert_eq!(preview.targets, vec![p(111)]);
    assert_eq!(preview.external_cli.len(), 2);
    let error = force_close_all(&f, &ctx()).unwrap_err();
    assert!(matches!(error, ProcessError::QuietTimeout {
        kind: QuietTimeoutKind::OrphanWriter, writers, ..
    } if writers == vec![p(111)]));
    assert_eq!(f.quit_count(), 0);
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.processes().lines().count(), 3);
}
#[test]
fn transition_rejects_external_before_quit_or_signal() {
    let mut f = Fake::with_processes(
        "111 /usr/local/bin/codex\n112 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT",
    );
    f.hold(111, ctx().codex_home.join("state_5.sqlite"));
    assert!(matches!(
        prepare_transition(&f, &ctx(), Duration::ZERO, ProcessPolicy::DesktopTransition),
        Err(ProcessError::ExternalWriters(_))
    ));
    assert!(f.killed.borrow().is_empty());
    assert!(!f.calls.borrow().contains(&Operation::QuitApp));
}
#[test]
fn transition_filter_is_chatgpt_path_only() {
    let mut f=Fake::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT\n112 /Applications/Codex.app/Contents/MacOS/Codex");
    f.install_bundle();
    assert_eq!(
        preview_stop(&f, &ctx(), ProcessPolicy::DesktopTransition)
            .unwrap()
            .targets
            .iter()
            .map(|p| p.pid)
            .collect::<Vec<_>>(),
        vec![111]
    );
    f.quit_removes.set(true);
    prepare_transition(&f, &ctx(), Duration::ZERO, ProcessPolicy::DesktopTransition).unwrap();
    assert_eq!(f.quit_count(), 1);
    assert!(f.killed.borrow().is_empty());
    assert_eq!(
        f.processes(),
        "112 /Applications/Codex.app/Contents/MacOS/Codex"
    );
}
#[test]
fn signal_errors_attempt_all_targets_and_timeout_retries() {
    let f = Fake::with_processes("111 codex\n112 codex-nightly");
    let e = force_kill_targets(&f, &[p(111), p(112)]).unwrap_err();
    assert!(e.to_string().contains("111"));
    assert!(e.to_string().contains("112"));
    assert!(f.killed.borrow().is_empty());
    assert!(matches!(
        kill_codex_targets_until_clear(&f, &ctx()),
        Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::OrphanWriter, writers, last_signal_error: None,
        }) if writers.iter().map(|p| p.pid).collect::<Vec<_>>() == vec![111, 112]
    ));
    assert_eq!(f.time.get(), Duration::from_secs(3));
    // Ten 300 ms retries of both PIDs plus the observation at the deadline.
    assert_eq!(
        f.calls
            .borrow()
            .iter()
            .filter(|op| **op == Operation::Processes)
            .count(),
        11
    );
    assert_eq!(f.quit_count(), 0);
    assert!(f.killed.borrow().is_empty());
}
#[test]
fn ps_failure_propagates_without_signal() {
    let f = Fake::with_processes("111 codex");
    f.ps_fails.set(true);
    assert!(matches!(
        force_close_all(&f, &ctx()),
        Err(ProcessError::Command {
            operation: "ps",
            ..
        })
    ));
    assert!(f.killed.borrow().is_empty());
}
#[test]
fn protected_unknown_db_holder_blocks_empty_success() {
    let mut f = Fake::default();
    let c = ctx();
    let db = c.codex_home.join("state_1.sqlite");
    f.files.insert(db.clone(), String::new());
    f.dirs.insert(c.codex_home.clone(), vec![db]);
    f.holders.insert(88, "/synthetic/editor".into());
    assert!(
        matches!(kill_codex_targets_until_clear(&f,&c),Err(ProcessError::ProtectedDbHolders(p))if p[0].pid==88)
    );
    assert!(f.killed.borrow().is_empty());
}
#[test]
fn tracker_counts_new_pids_but_not_reordering_or_subsets() {
    let mut t = WriterGenerationTracker::new(false);
    assert_eq!(t.observe(&[p(2), p(1), p(1)]), Generation::Initial);
    assert_eq!(t.observe(&[p(1)]), Generation::Retry);
    assert_eq!(t.observe(&[p(3)]), Generation::Respawn);
    assert_eq!(t.observe(&[]), Generation::Empty);
    assert_eq!(t.observe(&[p(3)]), Generation::Respawn);
}
#[test]
fn quiet_requires_700ms_continuously_empty() {
    let f = Fake::default();
    assert_eq!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::from_secs(2),
            false,
            ProcessPolicy::ForceCloseAll
        )
        .unwrap(),
        0
    );
    assert_eq!(f.time.get(), Duration::from_millis(720));
}
#[test]
fn quiet_success_does_not_repeat_signal_to_persistent_generation() {
    let f = Fake::with_desktop();
    assert!(matches!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::from_secs(1),
            false,
            ProcessPolicy::ForceCloseAll
        ),
        Err(ProcessError::QuietTimeout { .. })
    ));
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.quit_count(), 1);
}
#[test]
fn quiet_retries_three_failed_signals() {
    let f = Fake::with_desktop();
    f.quit_fails.set(true);
    assert!(matches!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::from_secs(9),
            false,
            ProcessPolicy::ForceCloseAll
        ),
        Err(ProcessError::QuietTimeout {
            last_signal_error: Some(_),
            ..
        })
    ));
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.quit_count(), 3);
    assert_eq!(f.time.get(), Duration::from_millis(160));
}
#[test]
fn quiet_new_generation_after_empty_counts_respawn() {
    let mut f = Fake::default();
    f.install_bundle();
    f.quit_removes.set(true);
    f.frames.borrow_mut().push((
        Duration::from_millis(320),
        "112 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT".into(),
    ));
    assert_eq!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::from_secs(3),
            false,
            ProcessPolicy::ForceCloseAll
        )
        .unwrap(),
        1
    );
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.quit_count(), 1);
    assert_eq!(f.time.get(), Duration::from_millis(1120));
}
#[test]
fn launch_validates_main_and_activates_twice() {
    let mut f = Fake::default();
    f.install_bundle();
    f.launch_after = Some(Duration::from_millis(200));
    assert_eq!(launch_codex_app(&f, &ctx()).unwrap(), 501);
    assert_eq!(f.open_count.get(), 2);
    assert_eq!(f.time.get(), Duration::from_millis(200));
}
#[test]
fn launch_missing_bundle_never_opens() {
    let f = Fake::default();
    assert!(matches!(
        launch_codex_app(&f, &ctx()),
        Err(ProcessError::NotFound(_))
    ));
    assert_eq!(f.open_count.get(), 0);
}
#[test]
fn launch_timeout_and_second_activation_error_propagate() {
    let mut f = Fake::default();
    f.install_bundle();
    assert!(matches!(
        launch_codex_app(&f, &ctx()),
        Err(ProcessError::LaunchTimeout(_))
    ));
    assert_eq!(f.time.get(), Duration::from_secs(10));
    assert_eq!(f.open_count.get(), 1);
    f.launch_after = Some(Duration::ZERO);
    f.open_count.set(0);
    f.open_fails_at.set(2);
    assert!(matches!(
        launch_codex_app(&f, &ctx()),
        Err(ProcessError::Command {
            operation: "open",
            ..
        })
    ));
}
#[test]
fn not_running_skips_grace_period_and_quit() {
    let f = Fake::with_processes("111 codex-nightly");
    f.frames
        .borrow_mut()
        .push((Duration::from_millis(300), String::new()));
    prepare_transition(
        &f,
        &ctx(),
        Duration::from_secs(30),
        ProcessPolicy::ForceCloseAll,
    )
    .unwrap();
    assert_eq!(f.time.get(), Duration::ZERO);
    assert!(f.killed.borrow().is_empty());
    assert!(!f.calls.borrow().contains(&Operation::QuitApp));
}
#[test]
fn graceful_quit_failure_is_ignored_before_policy_force_fallback() {
    let mut f = Fake::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
    f.install_bundle();
    f.quit_fails.set(true);
    let error = prepare_transition(
        &f,
        &ctx(),
        Duration::from_millis(200),
        ProcessPolicy::DesktopTransition,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ProcessError::Command {
            operation: "osascript quit",
            ..
        }
    ));
    assert_eq!(f.quit_count(), 1);
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.time.get(), Duration::ZERO);
    assert!(f.processes().starts_with("111 "));
}
#[test]
fn background_fence_counts_respawn_and_never_rekills_successful_generation() {
    let f = Fake::with_desktop();
    let mut poller = FencePoller::default();
    assert_eq!(
        poller
            .poll(&f, &ctx(), ProcessPolicy::ForceCloseAll)
            .unwrap(),
        Generation::Respawn
    );
    assert_eq!(poller.respawns(), 1);
    assert_eq!(
        poller
            .poll(&f, &ctx(), ProcessPolicy::ForceCloseAll)
            .unwrap(),
        Generation::Persistent
    );
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.quit_count(), 1);
    assert!(!poller.tainted());
}
#[test]
fn background_fence_marks_any_failed_poll_and_stops_retrying_generation_after_three_failures() {
    let f = Fake::with_desktop();
    f.quit_fails.set(true);
    let mut poller = FencePoller::default();
    for _ in 0..3 {
        assert!(poller
            .poll(&f, &ctx(), ProcessPolicy::ForceCloseAll)
            .is_err())
    }
    assert!(poller.tainted());
    assert_eq!(
        poller
            .poll(&f, &ctx(), ProcessPolicy::ForceCloseAll)
            .unwrap(),
        Generation::Persistent
    );
    assert!(f.killed.borrow().is_empty());
    assert_eq!(f.quit_count(), 3);
    f.ps_fails.set(true);
    assert!(poller
        .poll(&f, &ctx(), ProcessPolicy::ForceCloseAll)
        .is_err());
    assert_eq!(poller.respawns(), 1);
}
struct LockedFake(std::sync::Mutex<Fake>);
impl Runner for LockedFake {
    fn output(&self, op: &Operation) -> io::Result<CommandOutput> {
        self.0.lock().unwrap().output(op)
    }
    fn signal_kill(&self, pid: u32) -> io::Result<()> {
        self.0.lock().unwrap().signal_kill(pid)
    }
    fn exists(&self, p: &Path) -> bool {
        self.0.lock().unwrap().exists(p)
    }
    fn is_file(&self, p: &Path) -> bool {
        self.0.lock().unwrap().is_file(p)
    }
    fn read_text(&self, p: &Path) -> io::Result<String> {
        self.0.lock().unwrap().read_text(p)
    }
    fn read_dir(&self, p: &Path) -> io::Result<Vec<PathBuf>> {
        self.0.lock().unwrap().read_dir(p)
    }
    fn process_id(&self) -> u32 {
        999
    }
    fn now(&self) -> Duration {
        self.0.lock().unwrap().now()
    }
    fn sleep(&self, d: Duration) {
        self.0.lock().unwrap().sleep(d);
        std::thread::yield_now();
    }
}
#[test]
fn actual_named_fence_thread_runs_only_fake_operations_then_joins() {
    let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(Fake::default())));
    let fence = CodexTransitionFence::acquire(
        f.clone(),
        ctx(),
        Duration::ZERO,
        FenceMode::Strict,
        ProcessPolicy::DesktopTransition,
    )
    .unwrap();
    assert!(fence.initially_quiet());
    let report = fence.finish().unwrap();
    assert_eq!(
        report,
        FenceReport {
            respawns: 0,
            tainted: false
        }
    );
    assert!(f.0.lock().unwrap().killed.borrow().is_empty());
}
#[test]
fn strict_fence_rejects_and_best_effort_preserves_taint() {
    let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(Fake::with_processes(
        "111 codex",
    ))));
    f.0.lock()
        .unwrap()
        .hold(111, ctx().codex_home.join("state_5.sqlite-shm"));
    assert!(matches!(
        CodexTransitionFence::acquire(
            f.clone(),
            ctx(),
            Duration::ZERO,
            FenceMode::Strict,
            ProcessPolicy::DesktopTransition
        ),
        Err(ProcessError::ExternalWriters(_))
    ));
    assert!(matches!(
        CodexTransitionFence::acquire(
            f.clone(),
            ctx(),
            Duration::ZERO,
            FenceMode::BestEffort,
            ProcessPolicy::DesktopTransition
        ),
        Err(ProcessError::ExternalWriters(_))
    ));
    // A transient failed ps still exercises the original best-effort taint path.
    f.0.lock().unwrap().holders.clear();
    f.0.lock().unwrap().ps_fails.set(true);
    let fence = CodexTransitionFence::acquire(
        f.clone(),
        ctx(),
        Duration::ZERO,
        FenceMode::BestEffort,
        ProcessPolicy::DesktopTransition,
    )
    .unwrap();
    assert!(!fence.initially_quiet());
    assert!(fence.finish().unwrap().tainted);
    assert!(f.0.lock().unwrap().killed.borrow().is_empty());
}
#[test]
fn relaunch_policy_captures_actual_initial_state_and_requires_successful_verification() {
    let mut f = Fake::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
    f.install_bundle();
    let policy =
        CodexRelaunchPolicy::capture(&f, &ctx(), RelaunchRequest::RestorePreviousRunningState);
    f.frames.borrow_mut().clear();
    assert_eq!(
        policy.after_verification_result(&f, &ctx(), &Err::<(), _>("verify failed")),
        RelaunchOutcome::Skipped
    );
    assert_eq!(f.open_count.get(), 0);
    assert!(matches!(
        policy.after_verification_result(&f, &ctx(), &Ok::<_, ()>(())),
        RelaunchOutcome::Warning(ProcessError::LaunchTimeout(_))
    ));
    assert_eq!(f.open_count.get(), 1);
}
#[test]
fn relaunch_policy_skips_unrequested_initially_closed_or_currently_running() {
    let mut f = Fake::default();
    f.install_bundle();
    for request in [
        RelaunchRequest::LeaveClosed,
        RelaunchRequest::RestorePreviousRunningState,
    ] {
        let policy = CodexRelaunchPolicy::capture(&f, &ctx(), request);
        assert_eq!(
            policy.after_verification_result(&f, &ctx(), &Ok::<_, ()>(())),
            RelaunchOutcome::Skipped
        )
    }
    f.frames.borrow_mut().push((
        Duration::ZERO,
        "111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT".into(),
    ));
    let policy =
        CodexRelaunchPolicy::capture(&f, &ctx(), RelaunchRequest::RestorePreviousRunningState);
    assert_eq!(
        policy.after_verification_result(&f, &ctx(), &Ok::<_, ()>(())),
        RelaunchOutcome::Skipped
    );
    assert_eq!(f.open_count.get(), 0);
}
#[test]
fn relaunch_policy_launches_only_after_runner_observes_exit() {
    let mut f = Fake::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
    f.install_bundle();
    let policy =
        CodexRelaunchPolicy::capture(&f, &ctx(), RelaunchRequest::RestorePreviousRunningState);
    f.frames.borrow_mut().clear();
    f.launch_after = Some(Duration::from_millis(200));
    assert_eq!(
        policy.after_verification_result(&f, &ctx(), &Ok::<_, ()>(())),
        RelaunchOutcome::Started(501)
    );
    assert_eq!(f.open_count.get(), 2);
}
#[test]
fn quiet_timeout_distinguishes_empty_quit_blocked_and_orphan() {
    let f = Fake::default();
    assert!(matches!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::ZERO,
            false,
            ProcessPolicy::ForceCloseAll
        ),
        Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::UnconfirmedWindow,
            ..
        })
    ));
    let mut f =
        Fake::with_processes("112 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT\n111 codex");
    f.parents.insert(111, 112);
    f.quit_removes.set(true);
    assert!(matches!(
        prepare_transition(&f, &ctx(), Duration::ZERO, ProcessPolicy::ForceCloseAll),
        Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::OrphanWriter,
            ..
        })
    ));
    let mut f = Fake::with_processes("111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
    f.install_bundle();
    assert!(matches!(
        enforce_quiet_window(
            &f,
            &ctx(),
            Duration::ZERO,
            false,
            ProcessPolicy::ForceCloseAll
        ),
        Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::QuitBlocked,
            ..
        })
    ));
}
#[test]
fn discovery_checks_user_applications_before_sorted_metadata_fallback() {
    let mut f = Fake::default();
    let c = ctx();
    let user_bundle = c
        .user_home
        .as_ref()
        .unwrap()
        .join("Applications/ChatGPT.app");
    f.bundle = Some(user_bundle.clone());
    f.files
        .insert(user_bundle.join("Contents/MacOS/ChatGPT"), String::new());
    assert_eq!(codex_app_bundle_path(&f, &c), Some(user_bundle));
    assert!(!f.calls.borrow().contains(&Operation::FindBundles));
    let mut f = Fake::default();
    let bundle = PathBuf::from("/synthetic/metadata/ChatGPT.app");
    f.bundle = Some(bundle.clone());
    f.files
        .insert(bundle.join("Contents/MacOS/ChatGPT"), String::new());
    f.discovered = vec![
        "/synthetic/z-invalid.app".into(),
        bundle.clone(),
        bundle.clone(),
    ];
    assert_eq!(codex_app_bundle_path(&f, &c), Some(bundle.clone()));
    assert_eq!(f.calls.borrow().iter().filter(|op|matches!(op,Operation::BundleValue{bundle:b,field:BundleField::Identifier}if b==&bundle)).count(),1);
}
#[test]
fn invalid_bundle_main_and_first_open_failure_never_claim_started() {
    let mut f = Fake::default();
    f.bundle = Some("/Applications/ChatGPT.app".into());
    assert!(matches!(
        launch_codex_app(&f, &ctx()),
        Err(ProcessError::NotFound(_))
    ));
    assert_eq!(f.open_count.get(), 0);
    f.install_bundle();
    f.open_fails_at.set(1);
    assert!(matches!(
        launch_codex_app(&f, &ctx()),
        Err(ProcessError::Command {
            operation: "open",
            ..
        })
    ));
    assert!(!f.calls.borrow().contains(&Operation::Processes));
    assert_eq!(f.open_count.get(), 1);
}

#[test]
fn refused_quit_stops_both_policies_at_the_grace_deadline_without_any_signal() {
    for policy in [
        ProcessPolicy::ForceCloseAll,
        ProcessPolicy::DesktopTransition,
    ] {
        let f = Fake::with_desktop();
        let error = prepare_transition(&f, &ctx(), Duration::from_secs(5), policy).unwrap_err();
        assert!(error.to_string().contains("CODEX_QUIT_BLOCKED"));
        assert!(matches!(error, ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::QuitBlocked, writers, ..
        } if writers.len() == 1 && writers[0].pid == 111));
        assert_eq!(f.time.get(), Duration::from_secs(5));
        assert_eq!(f.quit_count(), 1);
        assert!(f.killed.borrow().is_empty());
        assert_eq!(f.open_count.get(), 0);
        assert!(f.processes().starts_with("111 "));
    }
}

#[test]
fn final_sweep_refuses_a_persistent_desktop_respawn_without_signals() {
    for policy in [
        ProcessPolicy::ForceCloseAll,
        ProcessPolicy::DesktopTransition,
    ] {
        let mut fake = Fake::default();
        fake.install_bundle();
        let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(fake)));
        let fence = CodexTransitionFence::acquire(
            f.clone(),
            ctx(),
            Duration::from_secs(5),
            FenceMode::Strict,
            policy,
        )
        .unwrap();
        f.0.lock().unwrap().frames.borrow_mut().push((
            Duration::ZERO,
            "113 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT".into(),
        ));
        assert!(matches!(fence.finish(), Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::QuitBlocked, writers, ..
        }) if writers.len() == 1 && writers[0].pid == 113));
        let fake = f.0.lock().unwrap();
        assert!(fake.quit_count() >= 1);
        assert!(fake.killed.borrow().is_empty());
        assert!(fake.processes().starts_with("113 "));
    }
}

#[test]
fn best_effort_cannot_turn_a_refused_desktop_quit_into_a_write_window() {
    let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(Fake::with_desktop())));
    assert!(matches!(
        CodexTransitionFence::acquire(
            f.clone(),
            ctx(),
            Duration::from_secs(5),
            FenceMode::BestEffort,
            ProcessPolicy::DesktopTransition,
        ),
        Err(ProcessError::QuietTimeout {
            kind: QuietTimeoutKind::QuitBlocked,
            ..
        })
    ));
    let fake = f.0.lock().unwrap();
    assert_eq!(fake.quit_count(), 1);
    assert!(fake.killed.borrow().is_empty());
}

#[test]
fn only_desktop_descendants_are_quit_and_foreign_homes_never_delay_repair() {
    let mut f = Fake::with_processes("3 /other/worker\n9 /Applications/ChatGPT.app/Contents/Resources/cua_node/bin/node_repl\n2 /Applications/ChatGPT.app/Contents/Resources/codex\n1 /usr/bin/launchd\n8 /bin/codex\n11 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT");
    f.parents.extend([(3, 2), (2, 11), (9, 8)]);
    f.hold(8, PathBuf::from("/synthetic/other/state_5.sqlite"));
    f.files
        .insert(ctx().codex_home.join("state_5.sqlite"), String::new());
    let preview = preview_repair_stop(&f, &ctx()).unwrap();
    assert_eq!(
        preview.targets.iter().map(|p| p.pid).collect::<Vec<_>>(),
        vec![2, 3, 11]
    );
    assert!(preview.external_holders.is_empty());
    f.frames.borrow_mut().push((
        Duration::ZERO,
        "8 /bin/codex\n9 /Applications/ChatGPT.app/Contents/Resources/cua_node/bin/node_repl"
            .into(),
    ));
    prepare_transition(
        &f,
        &ctx(),
        Duration::from_secs(5),
        ProcessPolicy::ForceCloseAll,
    )
    .unwrap();
    require_repair_quiet(&f, &ctx()).unwrap();
    assert_eq!(f.now(), Duration::ZERO);
    assert_eq!(f.quit_count(), 0);
    assert!(f.killed.borrow().is_empty());
    assert!(f.calls.borrow().iter().any(|op| matches!(op,Operation::DbHolders(paths) if paths == &[ctx().codex_home.join("state_5.sqlite")])));
}

#[test]
fn new_holder_in_window_aborts_with_pid_and_executable_for_all_three_files() {
    for suffix in ["", "-wal", "-shm"] {
        let mut f = Fake::with_processes("77 /home/Some Path/codex");
        let mut poller = FencePoller::default();
        let policy = ProcessPolicy::ForceCloseAll;
        assert_eq!(poller.poll(&f, &ctx(), policy).unwrap(), Generation::Empty);
        f.hold(77, ctx().codex_home.join(format!("state_5.sqlite{suffix}")));
        for error in [
            poller.poll(&f, &ctx(), policy).unwrap_err(),
            require_repair_quiet(&f, &ctx()).unwrap_err(),
            prepare_transition(&f, &ctx(), Duration::from_secs(5), policy).unwrap_err(),
        ] {
            assert!(matches!(error, ProcessError::ExternalWriters(_)));
            assert!(error.to_string().contains("PID 77 /home/Some Path/codex"));
        }
        assert!(poller.tainted());
        assert_eq!(f.quit_count(), 0);
        assert!(f.killed.borrow().is_empty());
        assert_eq!(f.now(), Duration::ZERO);
    }
}

#[test]
fn transient_target_holder_in_background_is_fatal_even_after_release() {
    let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(Fake::with_processes(
        "45 /cli/codex",
    ))));
    let fence = CodexTransitionFence::acquire(
        f.clone(),
        ctx(),
        Duration::ZERO,
        FenceMode::Strict,
        ProcessPolicy::DesktopTransition,
    )
    .unwrap();
    fence.during_repair(|| {
        check_repair_fence().unwrap();
        f.0.lock()
            .unwrap()
            .hold(45, ctx().codex_home.join("state_5.sqlite-wal"));
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while check_repair_fence().is_ok() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        f.0.lock().unwrap().holders.clear();
        assert!(matches!(
            check_repair_fence(),
            Err(ProcessError::ExternalWriters(_))
        ));
    });
    assert!(matches!(fence.finish(),Err(ProcessError::ExternalWriters(p)) if p[0].pid==45));
    check_repair_fence().unwrap();
    assert_eq!(f.0.lock().unwrap().quit_count(), 0);
}
#[test]
fn final_sweep_cannot_bless_a_new_external_holder() {
    let f = std::sync::Arc::new(LockedFake(std::sync::Mutex::new(Fake::with_processes(
        "78 /tools/app-server",
    ))));
    let fence = CodexTransitionFence::acquire(
        f.clone(),
        ctx(),
        Duration::ZERO,
        FenceMode::BestEffort,
        ProcessPolicy::ForceCloseAll,
    )
    .unwrap();
    f.0.lock()
        .unwrap()
        .hold(78, ctx().codex_home.join("state_5.sqlite"));
    assert!(matches!(fence.finish(),Err(ProcessError::ExternalWriters(p)) if p[0].pid==78));
    assert_eq!(f.0.lock().unwrap().quit_count(), 0);
}

#[test]
fn measured_quit_deadline_waits_only_for_the_tree_and_never_signals() {
    assert_eq!(DESKTOP_QUIT_TIMEOUT, Duration::from_secs(10));
    for policy in [
        ProcessPolicy::ForceCloseAll,
        ProcessPolicy::DesktopTransition,
    ] {
        for (exit_ms, expected_ms, success) in [
            (6100, 6100, true),
            (10000, 10000, true),
            (10100, 10000, false),
        ] {
            let mut f = Fake::with_desktop();
            f.parents.insert(112, 111);
            f.frames.borrow_mut().extend([
                (
                    Duration::ZERO,
                    "111 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT\n112 /helper".into(),
                ),
                (Duration::from_millis(5700), "112 /helper".into()),
                (Duration::from_millis(exit_ms), String::new()),
            ]);
            let result = prepare_transition(&f, &ctx(), DESKTOP_QUIT_TIMEOUT, policy);
            if success {
                result.unwrap();
                require_repair_quiet(&f, &ctx()).unwrap();
            } else {
                assert!(
                    matches!(result, Err(ProcessError::QuietTimeout { writers, .. }) if writers.len() == 1 && writers[0].pid == 112)
                );
            }
            assert_eq!(f.now(), Duration::from_millis(expected_ms));
            assert_eq!(f.quit_count(), 1);
            assert!(f.killed.borrow().is_empty());
        }
    }
}

// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{CannotWatch, Row, RowSource, RunWatchReports, WatchClock, WatchMode, WatchReport, WatchedChanges, Watcher, GROUP, LIST, OUT, WT};
use cjin_runner::{Ending, RunError, TestRun, Unkept};
use cjin_tracer::Traced;
use std::path::Path;
use tracer_fake::Fake;
#[path = "session/programs.rs"]
mod programs;
#[path = "session/outputs.rs"]
mod outputs;
fn report() -> Traced {
    Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }
}

struct TestClock(std::sync::Mutex<std::time::Instant>);

impl WatchClock for TestClock {
    fn now(&self) -> std::time::Instant { *self.0.lock().unwrap() }
}

struct TestWatcher {
    mode: WatchMode,
    reports: RunWatchReports,
    calls: std::sync::Mutex<Vec<&'static str>>,
    clock: TestClock,
    wait_first_report: bool,
}

impl TestWatcher {
    fn new(mode: WatchMode, reports: RunWatchReports) -> Self {
        Self { mode, reports, calls: Default::default(), clock: TestClock(std::sync::Mutex::new(std::time::Instant::now())), wait_first_report: false }
    }
}

impl Watcher for TestWatcher {
    fn mode(&self) -> WatchMode { self.mode }

    fn start(&self, _: &[std::path::PathBuf]) -> Result<(), CannotWatch> {
        self.calls.lock().unwrap().push("start");
        Ok(())
    }

    fn reports_for_run(&self, _: std::time::SystemTime, _: std::time::Instant) -> RunWatchReports {
        let first = {
            let mut calls = self.calls.lock().unwrap();
            calls.push("reports_for_run");
            calls.len() == 1
        };
        if self.wait_first_report && first {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        self.reports.clone()
    }

    fn drain_until(&self, deadline: std::time::Instant) -> Vec<WatchReport> {
        self.calls.lock().unwrap().push("drain_until");
        let now = self.clock.now();
        *self.clock.0.lock().unwrap() = deadline.max(now + std::time::Duration::from_millis(1));
        match &self.reports {
            RunWatchReports::Table(reports) => reports.clone(),
            _ => Vec::new(),
        }
    }
}

fn judge_watch_mode(mode: Option<WatchMode>) {
    let tmp = tempfile::tempdir().unwrap();
    let instant = std::time::Instant::now();
    let reports = match mode {
        Some(WatchMode::Legacy) => RunWatchReports::Legacy(WatchedChanges::default()),
        Some(WatchMode::Files | WatchMode::Directories) => RunWatchReports::Table(vec![WatchReport::Lost { since: instant, received: instant, folder: None }]),
        _ => RunWatchReports::Off,
    };
    let mut watcher = TestWatcher::new(mode.unwrap_or(WatchMode::Off), reports);
    watcher.wait_first_report = mode == Some(WatchMode::Legacy);
    let events = mode.map(|_| &watcher as &dyn Watcher);
    let mut trace = report();
    trace.wall = std::time::Duration::from_millis(37);
    let before = watcher.clock.now();
    let (run, _) = run_with_events(tmp.path(), trace, &[], events, |_, _| {}).unwrap();
    assert_eq!(watcher.clock.now(), before);
    assert_eq!(run.outcome, "pass");
    assert_eq!(run.duration_ms, Some(37));
    assert_eq!(run.file_duration_ms, None);

    std::fs::create_dir(tmp.path().join("src")).unwrap();
    let before = watcher.clock.now();
    let result = run_with_events(tmp.path(), report(), &[], events, |eval, command| {
        command.rows.push(eval.now(LIST, "src"));
        std::fs::write(tmp.path().join("src/new"), "new").unwrap();
    });
    assert_eq!(watcher.clock.now(), before);
    assert!(pending(result, true).contains("src changed while p:test ran"));
    let calls = watcher.calls.lock().unwrap();
    if mode == Some(WatchMode::Legacy) {
        assert_eq!(&*calls, &["reports_for_run", "reports_for_run"]);
    } else {
        assert!(calls.is_empty(), "{calls:?}");
    }
}

macro_rules! watch_mode_case {
    ($name:ident, $mode:expr) => {
        #[test]
        fn $name() { judge_watch_mode($mode); }
    };
}

watch_mode_case!(watch_absent_keeps_timing_and_end_look, None);
watch_mode_case!(watch_off_keeps_timing_and_end_look, Some(WatchMode::Off));
watch_mode_case!(watch_files_keeps_timing_and_end_look, Some(WatchMode::Files));
watch_mode_case!(watch_directories_keeps_timing_and_end_look, Some(WatchMode::Directories));
watch_mode_case!(watch_legacy_keeps_timing_and_end_look, Some(WatchMode::Legacy));

fn run(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: WatchedChanges,
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<(TestRun, Vec<String>), RunError> {
    let watcher = TestWatcher::new(WatchMode::Legacy, RunWatchReports::Legacy(events));
    run_with_events(top, trace, tracked, Some(&watcher), prepare)
}
fn run_with_events(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: Option<&dyn Watcher>,
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<(TestRun, Vec<String>), RunError> {
    let evaluator = Evaluator::new(top).set_up().unwrap();
    let tracer = Fake::new([trace]);
    let ctx = Execution {
        config: &Default::default(),
        tracer: &tracer,
        evaluator: &evaluator,
        state: top,
        tools: None,
        events,
        tracked: &tracked.iter().map(|s| s.to_string()).collect(),
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let mut command = Command {
        program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
        args: vec![], cwd: top.into(), env: vec![], rows: vec![], graph: None,
        grace: std::time::Duration::ZERO, untracked: Vec::new(), rewrites: None,
    };
    let started = begin(&ctx);
    prepare(&evaluator, &mut command);
    let faults = std::cell::RefCell::new(Vec::new());
    let result = execute(&ctx, &case, started, command, |_| Ok(()), &|_| {}, &|_| {}, &|msg| {
        faults.borrow_mut().push(msg.to_owned());
    });
    result.map(|run| (run, faults.into_inner())).map_err(|refused| refused.error)
}

fn pending(result: Result<(TestRun, Vec<String>), RunError>, changed: bool) -> String {
    let Ending::Pending { message, tracer_fault, unkept, fault, retry_on_change, .. } = result.unwrap_err().ending else { panic!("fatal error") };
    assert_eq!(fault, None);
    assert_eq!(retry_on_change, None, "{message}");
    assert_eq!((tracer_fault, matches!(unkept, Some(Unkept::Changed(_)))), (false, changed), "{message}");
    message
}

#[test]
fn end_look_keeps_unchanged_names_and_rejects_unexplained_changes() {
    for (label, renamed, unresolved, back, kept) in [
        ("resolved removal", false, false, false, true),
        ("unresolved removal", false, true, false, true),
        ("unresolved rename back", true, true, true, true),
        ("unresolved rename left in place", true, true, false, false),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let folder = top.join("src");
        std::fs::create_dir(&folder).unwrap();
        let original = folder.join("original");
        let transient = folder.join("transient");
        if renamed { std::fs::write(&original, "data").unwrap(); }
        tracer_fake::settle(&folder, None);
        let mut trace = report();
        if renamed {
            trace.renamed.insert(transient.clone(), original.clone());
            if back { trace.renamed.insert(original.clone(), transient.clone()); }
            if unresolved {
                trace.unresolved_rename_from.insert(original.clone());
                trace.unresolved_rename_to.insert(transient.clone());
                if back {
                    trace.unresolved_rename_from.insert(transient.clone());
                    trace.unresolved_rename_to.insert(original.clone());
                }
            }
        } else {
            trace.removed.insert(transient.clone());
            if unresolved { trace.unresolved_removed.insert(transient.clone()); }
        }
        let result = run(&top, trace, &[], Default::default(), |eval, command| {
            command.rows.push(eval.now(LIST, "src"));
            if renamed {
                std::fs::rename(&original, &transient).unwrap();
                if back { std::fs::rename(&transient, &original).unwrap(); }
            } else {
                std::fs::write(&transient, "data").unwrap();
                std::fs::remove_file(&transient).unwrap();
            }
        });
        if kept {
            assert_eq!(result.unwrap().0.outcome, "pass", "{label}");
        } else {
            assert!(pending(result, true).contains("src changed while p:test ran"), "{label}");
        }
    }
}

#[test]
fn edit_after_begin_leaves_the_test_pending() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("x");
    std::fs::write(&file, "before").unwrap();
    tracer_fake::settle(tmp.path(), None);
    let result = run(tmp.path(), report(), &[], Default::default(), |eval, command| {
        command.rows.push(eval.now(WT, "x"));
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(file, "after").unwrap();
    });
    assert!(pending(result, true).contains("x changed while p:test ran"));
}

#[test]
fn an_event_counts_only_when_the_file_changed_after_the_start() {
    for (label, written_after_start) in [("written before the start", false), ("written after the start", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        std::fs::create_dir(top.join("sub")).unwrap();
        let file = top.join("sub/x");
        std::fs::write(&file, "before").unwrap();
        tracer_fake::settle(&top, None);
        let events = WatchedChanges { written: ["sub/x".into()].into(), named: Default::default(), lost: false, late: false, mark_error: None };
        let result = run(&top, report(), &[], events, |eval, command| {
            command.rows.push(eval.now(WT, "sub/x"));
            if written_after_start {
                std::thread::sleep(std::time::Duration::from_millis(10));
                std::fs::write(&file, "after").unwrap();
            }
        });
        if written_after_start || !cfg!(unix) {
            assert!(pending(result, true).contains("sub/x changed while p:test ran"), "{label}");
        } else {
            assert_eq!(result.unwrap().0.outcome, "pass", "{label}");
        }
    }
}

#[cfg(unix)]
#[test]
fn execution_does_not_reuse_a_link_row_when_only_its_target_was_made() {
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, SystemTime};

    for (made_name, reused) in [("target", false), ("link", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let top = std::fs::canonicalize(tmp.path()).unwrap();
        let target = top.join("target");
        std::fs::write(&target, "same bytes").unwrap();
        std::os::unix::fs::symlink("target", top.join("link")).unwrap();
        tracer_fake::settle(&top, None);
        let events = WatchedChanges { written: ["link".into()].into(), ..Default::default() };
        let result = run(&top, report(), &[], events, |eval, command| {
            let row = eval.now(WT, "link");
            command.rows.push(row.clone());
            std::thread::sleep(Duration::from_millis(10));
            std::fs::write(&target, "same bytes").unwrap();
            let meta = std::fs::metadata(&target).unwrap();
            let record = cjin_execution::Written {
                changed: SystemTime::UNIX_EPOCH + Duration::new(u64::try_from(meta.ctime()).unwrap(), u32::try_from(meta.ctime_nsec()).unwrap()),
                identity: (meta.dev(), meta.ino()), size: meta.len(), mode: meta.mode(),
            };
            command.rewrites = Some(cjin_execution::Rewrites {
                before: cjin_rows::BeforeRun::new(&[row], SystemTime::UNIX_EPOCH),
                modes: [("link".into(), record.mode)].into(),
                made: [(top.join(made_name), record)].into(),
                locks: Default::default(),
                stamp: Box::new(cjin_execution::read_written),
            });
        });
        if reused {
            assert_eq!(result.unwrap().0.outcome, "pass", "{made_name}");
        } else {
            assert!(pending(result, true).contains("link changed while p:test ran"), "{made_name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_counts_when_its_target_changed_after_the_start() {
    for (label, written_after_start) in [("target written before the start", false), ("target written after the start", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let target = top.join("t");
        std::fs::write(&target, "before").unwrap();
        std::fs::create_dir(top.join("sub")).unwrap();
        std::os::unix::fs::symlink("../t", top.join("sub/link")).unwrap();
        tracer_fake::settle(&top, None);
        let events = WatchedChanges { written: ["sub/link".into()].into(), named: Default::default(), lost: false, late: false, mark_error: None };
        let result = run(&top, report(), &[], events, |eval, command| {
            command.rows.push(eval.now(WT, "sub/link"));
            if written_after_start {
                std::thread::sleep(std::time::Duration::from_millis(10));
                std::fs::write(&target, "after").unwrap();
            }
        });
        if written_after_start {
            assert!(pending(result, true).contains("sub/link changed while p:test ran"), "{label}");
        } else {
            assert_eq!(result.unwrap().0.outcome, "pass", "{label}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_to_a_missing_target_counts() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    std::fs::create_dir(top.join("sub")).unwrap();
    std::os::unix::fs::symlink("../missing", top.join("sub/link")).unwrap();
    tracer_fake::settle(&top, None);
    let events = WatchedChanges { written: ["sub/link".into()].into(), named: ["sub/link".into()].into(), lost: false, late: false, mark_error: None };
    let result = run(&top, report(), &[], events, |eval, command| command.rows.push(eval.now(LIST, "sub")));
    assert!(pending(result, true).contains("sub changed while p:test ran"));
}

#[test]
fn lost_event_or_changed_directory_member_refuses_recording() {
    for (events, why) in
        [
        (WatchedChanges { lost: true, ..Default::default() }, "a file event was lost"),
        (WatchedChanges { written: ["dir/new".into()].into(), named: ["dir/new".into()].into(), lost: false, late: false, mark_error: None }, "dir changed while"),
    ]
    {
        let result = run(Path::new("."), report(), &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old")));
        assert!(pending(result, true).contains(why));
    }
}

#[test]
fn untracked_open_keeps_the_verdict_and_names_each_input_once() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("Cargo.toml"));
    let (result, faults) = run(&top, trace, &[], Default::default(), |_, command| {
        command.untracked = vec!["local".into(), "Cargo.toml".into()];
    }).unwrap();
    assert_eq!(result.outcome, "pass");
    assert_eq!(result.untracked, ["Cargo.toml", "local"]);
    assert!(faults.is_empty(), "{faults:?}");
}

/// Ruling 69 (the k10 review): a file the test opened while it ran stays among its reads though it is also among
/// what it is built from (its group).
#[test]
fn a_file_read_while_running_stays_a_read_though_compiled_in() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.extend([top.join("Cargo.toml"), top.join("src/lib.rs")]);
    let (result, _) = run(&top, trace, &["Cargo.toml", "src/lib.rs"], Default::default(), |eval, cmd| {
        cmd.graph = Some(("package".into(), vec![eval.now(WT, "Cargo.toml")]));
    }).unwrap();
    let (name, hash, members) = result.group.unwrap();
    assert_eq!(members[0].name, "Cargo.toml");
    assert!(result.rows.contains(&Row::new(GROUP, name, hash)));
    assert!(result.rows.contains(&members[0]), "a read also compiled in left the reads: {:?}", result.rows);
    assert!(result.rows.iter().any(|r| r.kind == WT && r.name == "src/lib.rs"));
}

#[test]
fn only_protected_inert_programs_are_registered_unseen() {
    let programs = [
        "true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat", "sysctl",
        "sw_vers", "getconf", "launchctl", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar",
    ];
    let mut trace = report();
    trace.unseen = programs.iter().map(|n| format!("/usr/bin/{n} (Protected)")).collect();
    let (accepted, faults) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert!(faults.is_empty());
    for name in programs {
        assert!(accepted.rows.iter().any(|r| r.kind == OUT && r.name == format!("/usr/bin/{name}")));
    }
}

#[test]
fn lost_record_names_the_case_and_only_the_fault() {
    let mut trace = report();
    trace.unseen = [
        "/bin/kill (Protected)", "tools/sleep (Protected)", "/usr/bin/vm_stat (Protected)",
        "/bin/ps (Protected)", "bin/sync (ReadLost)",
    ].map(String::from).into();
    let (result, faults) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert_eq!(result.outcome, "pass");
    let [error] = faults.as_slice() else { panic!("{faults:?}") };
    assert!(error.starts_with("p:test") && error.contains("bin/sync (ReadLost)"), "{error}");
    assert!(!error.contains("Protected") && !error.contains("Repeat the same command"), "{error}");
}

#[test]
fn broken_traces_keep_the_result_and_name_the_program() {
    for unseen in ["reader", "/usr/bin/ld (ReadLost)", "true (NotInjected)", "cc"] {
        let mut trace = report();
        trace.unseen.push(unseen.into());
        let (result, faults) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
        assert_eq!(result.outcome, "pass");
        let [error] = faults.as_slice() else { panic!("{faults:?}") };
        assert!(error.contains(unseen), "{error}");
        assert!(!unseen.ends_with("(NotInjected)") || error.contains("killed before the tracer loaded"), "{error}");
    }
}

#[test]
fn a_tracer_that_cannot_start_runs_untraced_names_the_fault_and_keeps_the_verdict() {
    for (label, code, output, fault, outcome) in [
        ("passing", Some(0), "1 passed in 0.01s", None, "pass"),
        ("failing", Some(1), "1 failed in 0.01s", None, "fail"),
        ("passing with start fault", Some(0), "1 passed in 0.01s", Some(cjin_tracer::StartFault {
            reason: "tool-failed".into(),
            cause: "could not prepare the trace folder".into(),
            met: std::time::Instant::now(),
        }), "pass"),
    ] {
        let trace = Traced {
            code,
            output: output.into(),
            unseen: vec!["python (TracerCannotStart: could not make the scratch TMPDIR: x)".into()],
            fault,
            ..Default::default()
        };
        let result = run(Path::new("."), trace, &[], Default::default(), |_, _| {});
        assert!(result.is_ok(), "{label}: {:?}", result.as_ref().err());
        let (result, faults) = result.unwrap();
        assert_eq!(result.outcome, outcome, "{label}");
        assert_eq!(result.fault, None, "{label}");
        assert_eq!(faults, ["p:test: the tracer could not see python (TracerCannotStart: could not make the scratch TMPDIR: x). The results of p:test stand without those reads."], "{label}");
    }
}

#[test]
fn startup_faults_keep_results_and_exclude_system_protection() {
    for (unseen, named) in [("test (TracerCannotStart)", true), ("echo (TraceForbidden)", false)] {
        let mut trace = report();
        trace.unseen = vec!["reader (ReadLost)".into(), unseen.into()];
        let (result, faults) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
        assert_eq!(result.outcome, "pass", "{unseen}");
        let [fault] = faults.as_slice() else { panic!("{unseen}: {faults:?}") };
        assert!(fault.contains("reader (ReadLost)"), "{fault}");
        assert_eq!(fault.contains(unseen), named, "{fault}");
    }
}

// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, RowSource, GROUP, LIST, OUT, WT};
use cjin_runner::{RunError, TestRun};
use cjin_tracer::Traced;
use std::{collections::BTreeSet, path::Path};
use tracer_fake::Fake;
#[path = "session/programs.rs"]
mod programs;
#[path = "session/homebrew.rs"]
mod homebrew;
#[path = "session/outputs.rs"]
mod outputs;
fn report() -> Traced {
    Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }
}
fn run(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: (BTreeSet<String>, bool),
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<TestRun, RunError> {
    run_with_faults(top, trace, tracked, events, prepare, &[])
}

fn run_with_faults(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: (BTreeSet<String>, bool),
    prepare: impl FnOnce(&Evaluator, &mut Command),
    expected: &[&str],
) -> Result<TestRun, RunError> {
    let evaluator = Evaluator::new(top);
    let tracer = Fake::new([trace]);
    let ctx = Execution {
        config: &Default::default(),
        tracer: &tracer,
        evaluator: &evaluator,
        state: top,
        tools: None,
        events: Some(&|_| events.clone()),
        tracked: &tracked.iter().map(|s| s.to_string()).collect(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let mut command = Command { program: "python".into(), cases: 1, args: vec![], cwd: top.into(), env: vec![], rows: vec![], graph: None, quiet: None, grace: std::time::Duration::ZERO };
    let started = begin(&ctx);
    prepare(&evaluator, &mut command);
    let faults = std::cell::RefCell::new(Vec::new());
    let result = execute(&ctx, &case, started, command, |_| Ok(()), &|_| {}, &|entry| faults.borrow_mut().push(entry.to_owned()))
        .map_err(|refused| refused.error);
    assert_eq!(faults.into_inner(), expected);
    result
}

fn pending(result: Result<TestRun, RunError>, fault: bool, changed: bool) -> String {
    let RunError::Pending { message, tracer_fault, tree_changed, fault: repeat, retry_on_change, .. } = result.unwrap_err() else { panic!("fatal error") };
    if changed {
        assert_eq!(retry_on_change, None, "{message}");
    }
    assert_eq!(repeat.is_some(), fault, "{message}");
    assert_eq!((tracer_fault, tree_changed), (fault, changed), "{message}");
    message
}

#[test]
fn edit_after_begin_leaves_the_test_pending() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("x");
    std::fs::write(&file, "before").unwrap();
    let result = run(tmp.path(), report(), &[], Default::default(), |eval, command| {
        command.rows.push(eval.now(WT, "x"));
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(file, "after").unwrap();
    });
    assert!(pending(result, false, true).contains("x changed while p:test ran"));
}

#[test]
fn lost_event_or_changed_directory_member_refuses_recording() {
    for (events, why) in
        [((BTreeSet::new(), true), "a file event was lost"), ((["dir/new".into()].into(), false), "dir changed while")]
    {
        let result = run(Path::new("."), report(), &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old")));
        assert!(pending(result, false, true).contains(why));
    }
}

#[test]
fn untracked_open_refuses_recording() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("Cargo.toml"));
    let result = run(&top, trace, &[], Default::default(), |_, _| {});
    assert_eq!(pending(result, false, false),
        "p:test reads Cargo.toml, which git does not track. Track it, or declare it as outside in jin.toml.");
}

/// Ruling 69 (the k10 review): a file the test opened while it ran stays among its reads though it is also among
/// what it is built from (its group).
#[test]
fn a_file_read_while_running_stays_a_read_though_compiled_in() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.extend([top.join("Cargo.toml"), top.join("src/lib.rs")]);
    let result = run(&top, trace, &["Cargo.toml", "src/lib.rs"], Default::default(), |eval, cmd| {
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
    let accepted = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    for name in programs {
        assert!(accepted.rows.iter().any(|r| r.kind == OUT && r.name == format!("/usr/bin/{name}")));
    }
}

#[test]
fn lost_record_reports_only_the_fault_and_keeps_the_result() {
    let mut trace = report();
    trace.unseen = [
        "/bin/kill (Protected)", "tools/sleep (Protected)", "/usr/bin/vm_stat (Protected)",
        "/bin/ps (Protected)", "bin/sync (ReadLost)", "bin/sync (ReadLost)",
    ].map(String::from).into();
    let result = run_with_faults(Path::new("."), trace, &[], Default::default(), |_, _| {}, &["bin/sync (ReadLost)"]);
    assert_eq!(result.unwrap().outcome, "pass");
}

#[test]
fn local_trace_faults_preserve_the_result() {
    for unseen in ["reader", "/usr/bin/ld (ReadLost)", "true (NotInjected)", "cc", "child (Compat32)"] {
        let mut trace = report();
        trace.unseen.push(unseen.into());
        let result = run_with_faults(Path::new("."), trace, &[], Default::default(), |_, _| {}, &[unseen]);
        assert_eq!(result.unwrap().outcome, "pass", "{unseen}");
    }
}

#[test]
fn startup_faults_keep_results_and_exclude_system_protection() {
    for (unseen, expected) in [
        ("test (TracerCannotStart)", vec!["reader (ReadLost)", "test (TracerCannotStart)"]),
        ("echo (TraceForbidden)", vec!["reader (ReadLost)"]),
    ] {
        let mut trace = report();
        trace.unseen = vec!["reader (ReadLost)".into(), unseen.into()];
        let result = run_with_faults(Path::new("."), trace, &[], Default::default(), |_, _| {}, &expected);
        assert_eq!(result.unwrap().outcome, "pass", "{unseen}");
    }
}

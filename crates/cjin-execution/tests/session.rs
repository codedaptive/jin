// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, RowSource, GROUP, LIST, OUT, WT};
use cjin_runner::{Met, RunError, TestRun, UnseenProgram};
use procio::{Unseen, UnseenWhy::{NotInjected, Protected, ReadLost, TraceForbidden, TracerCannotStart}};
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
) -> Result<(TestRun, Vec<String>, Vec<UnseenProgram>), RunError> {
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
    let mut command = Command { program: "python".into(), cases: 1, args: vec![], cwd: top.into(), env: vec![], rows: vec![], graph: None, quiet: None, grace: std::time::Duration::ZERO, untracked: Vec::new() };
    let started = begin(&ctx);
    prepare(&evaluator, &mut command);
    let faults = std::cell::RefCell::new(Vec::new());
    let unseen = std::cell::RefCell::new(Vec::new());
    let result = execute(&ctx, &case, started, command, |_| Ok(()),
        &|entry| unseen.borrow_mut().push(entry), &|_| {}, &|msg| faults.borrow_mut().push(msg.to_owned()));
    result.map(|run| (run, faults.into_inner(), unseen.into_inner())).map_err(|refused| refused.error)
}

fn pending(result: Result<(TestRun, Vec<String>, Vec<UnseenProgram>), RunError>, changed: bool) -> String {
    let RunError::Pending { message, tracer_fault, tree_changed, fault, retry_on_change, .. } = result.unwrap_err() else { panic!("fatal error") };
    assert_eq!(fault, None);
    assert_eq!(retry_on_change, None, "{message}");
    assert_eq!((tracer_fault, tree_changed), (false, changed), "{message}");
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
    assert!(pending(result, true).contains("x changed while p:test ran"));
}

#[test]
fn lost_event_or_changed_directory_member_refuses_recording() {
    for (events, why) in
        [((BTreeSet::new(), true), "a file event was lost"), ((["dir/new".into()].into(), false), "dir changed while")]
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
    let (result, faults, _) = run(&top, trace, &[], Default::default(), |_, command| {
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
    let (result, ..) = run(&top, trace, &["Cargo.toml", "src/lib.rs"], Default::default(), |eval, cmd| {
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
    trace.unseen = programs.iter().map(|n| Unseen { program: format!("/usr/bin/{n}").into(), why: Protected }).collect();
    let (accepted, faults, unseen) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert!(faults.is_empty());
    assert!(unseen.is_empty());
    for name in programs {
        assert!(accepted.rows.iter().any(|r| r.kind == OUT && r.name == format!("/usr/bin/{name}")));
    }
}

fn running(program: &str, reason: procio::UnseenWhy) -> UnseenProgram {
    UnseenProgram { program: program.into(), reason, met: Met::Running { test: "p:test".into() } }
}

#[test]
fn lost_record_names_the_case_and_only_the_fault() {
    let mut trace = report();
    trace.unseen = ["/bin/kill", "tools/sleep", "/usr/bin/vm_stat", "/bin/ps"]
        .map(|program| Unseen { program: program.into(), why: Protected }).into();
    trace.unseen.push(Unseen { program: "bin/sync".into(), why: ReadLost });
    let (result, faults, unseen) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert_eq!(result.outcome, "pass");
    assert!(faults.is_empty());
    assert_eq!(unseen, [running("bin/sync", ReadLost)]);
}

#[test]
fn broken_traces_keep_the_result_and_name_the_program() {
    for (program, why) in [("reader", ReadLost), ("/usr/bin/ld", ReadLost), ("true", NotInjected), ("cc", NotInjected)] {
        let mut trace = report();
        trace.unseen.push(Unseen { program: program.into(), why: why.clone() });
        let (result, faults, unseen) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
        assert_eq!(result.outcome, "pass");
        assert!(faults.is_empty());
        assert_eq!(unseen, [running(program, why)]);
    }
}

#[test]
fn startup_faults_keep_results_and_report_both_programs() {
    for (program, why) in [("test", TracerCannotStart), ("echo", TraceForbidden)] {
        let mut trace = report();
        trace.unseen = vec![Unseen { program: "reader".into(), why: ReadLost }, Unseen { program: program.into(), why: why.clone() }];
        let (result, faults, unseen) = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
        assert_eq!(result.outcome, "pass");
        assert!(faults.is_empty());
        assert_eq!(unseen, [running("reader", ReadLost), running(program, why)]);
    }
}

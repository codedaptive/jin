use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, RowSource, GROUP, LIST, OUT, WT};
use cjin_runner::TestRun;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use std::path::Path;
use tracer_fake::Fake;

fn report() -> Traced {
    Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }
}
fn run(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: (BTreeSet<String>, bool),
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<TestRun, String> {
    let evaluator = Evaluator::new(top);
    let tracer = Fake::new([trace]);
    let ctx = Execution {
        config: &Default::default(),
        tracer: &tracer,
        evaluator: &evaluator,
        state: top,
        tools: None,
        events: Some(&|| events.clone()),
        tracked: &tracked.iter().map(|s| s.to_string()).collect(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let mut command = Command { program: "python".into(), args: vec![], cwd: top.into(), env: vec![], rows: vec![], graph: None };
    let started = begin(&ctx);
    prepare(&evaluator, &mut command);
    execute(&ctx, &case, started, command, |_| Ok(()))
}

#[test]
fn edit_after_begin_refuses_the_result() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("x");
    std::fs::write(&file, "before").unwrap();
    let result = run(tmp.path(), report(), &[], Default::default(), |eval, command| {
        command.rows.push(eval.now(WT, "x"));
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(file, "after").unwrap();
    }).unwrap();
    assert!(result.refused.unwrap().contains("x changed while p:test ran"));
}

#[test]
fn lost_event_or_changed_directory_member_refuses_recording() {
    for (events, why) in
        [((BTreeSet::new(), true), "a file event was lost"), ((["dir/new".into()].into(), false), "dir changed while")]
    {
        let result = run(Path::new("."), report(), &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old"))).unwrap();
        assert!(result.refused.unwrap().contains(why));
    }
}

#[test]
fn untracked_open_refuses_recording() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("Cargo.toml"));
    let result = run(&top, trace, &[], Default::default(), |_, _| {}).unwrap();
    assert_eq!(result.refused.unwrap(),
        "p:test reads Cargo.toml, which git does not track. Track it, or declare it as outside in jin.toml.");
}

#[test]
fn compilation_members_do_not_repeat_as_read_rows() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.extend([top.join("Cargo.toml"), top.join("src/lib.rs")]);
    let result = run(&top, trace, &["Cargo.toml", "src/lib.rs"], Default::default(), |eval, cmd| {
        cmd.graph = Some(("package".into(), vec![eval.now(WT, "Cargo.toml")]));
    }).unwrap();
    assert_eq!(result.refused, None);
    let (name, hash, members) = result.group.unwrap();
    assert_eq!(members[0].name, "Cargo.toml");
    assert!(result.rows.contains(&Row::new(GROUP, name, hash)));
    assert!(!result.rows.contains(&members[0]));
    assert!(result.rows.iter().any(|r| r.kind == WT && r.name == "src/lib.rs"));
}

#[test]
fn only_protected_inert_programs_are_registered_unseen() {
    let programs = [
        "true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat", "sysctl",
        "sw_vers", "getconf", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar",
    ];
    let mut trace = report();
    trace.unseen = programs.iter().map(|n| format!("/usr/bin/{n} (Protected)")).collect();
    let accepted = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert_eq!(accepted.refused, None);
    for name in programs {
        assert!(accepted.rows.iter().any(|r| r.kind == OUT && r.name == format!("/usr/bin/{name}")));
    }
    let mut trace = report();
    trace.unseen.push("/bin/sh (Protected)".into());
    let refused = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    assert!(refused.refused.unwrap().contains("could not see /bin/sh (Protected)"));
    assert!(!refused.rows.iter().any(|r| r.kind == OUT));
}

#[test]
fn broken_traces_never_return_a_recordable_result() {
    for unseen in ["reader", "test (TracerCannotStart)", "/usr/bin/ld (ReadLost)", "echo (TraceForbidden)", "true (NotInjected)", "cc"] {
        let mut trace = report();
        trace.unseen.push(unseen.into());
        let error = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).err().unwrap();
        assert!(error.starts_with("4:") && error.contains(unseen), "{error}");
    }
}

// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::{Met, RunError, TestRun, UnseenProgram};
use cjin_tracer::Traced;
use procio::{Unseen, UnseenWhy::{CopyFailed, NotInjected, Protected, ReadLost}};
use std::{cell::RefCell, path::Path};
use tracer_fake::Fake;

fn run(trace: Traced, unseen: &dyn Fn(UnseenProgram), faulted: &dyn Fn(&str)) -> Result<TestRun, RunError> {
    let top = Path::new(".");
    let ctx = Execution {
        config: &Default::default(),
        tracer: &Fake::new([trace]),
        evaluator: &Evaluator::new(top),
        state: top,
        tools: None,
        events: Some(&|_| Default::default()),
        tracked: &Default::default(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command {
        program: "python".into(), cases: 1, args: vec![], cwd: top.into(), env: vec![], rows: vec![],
        graph: None, quiet: None, grace: std::time::Duration::ZERO,
        untracked: Vec::new(),
    };
    execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), unseen, &|_| {}, faulted).map_err(|refused| refused.error)
}

#[test]
fn each_unseen_program_is_reported_once_with_its_reason_and_test() {
    let entry = |program: &str, why| Unseen { program: program.into(), why };
    let running = |program: &str, reason| UnseenProgram {
        program: program.into(), reason, met: Met::Running { test: "p:test".into() },
    };
    let ssh = "/usr/bin/ssh-keygen";
    let sign = "/usr/bin/codesign";
    let xcode = "/Applications/Xcode-beta.app/Contents/Developer/usr/bin/xcodebuild";
    let pass = "1 passed in 0.01s";
    for (row, unseen, code, output, outcome, expected) in [
        ("copy", vec![entry(ssh, Protected)], 0, pass, "pass", vec![running(ssh, Protected)]),
        ("copy failure verdict", vec![entry(ssh, Protected)], 1, "1 failed in 0.01s", "fail", vec![running(ssh, Protected)]),
        ("signed", vec![entry("/usr/bin/xcrun", CopyFailed("code signature has entitlements".into()))],
            0, pass, "pass", vec![running("/usr/bin/xcrun", CopyFailed("code signature has entitlements".into()))]),
        ("hardened", vec![entry(xcode, Protected)], 0, pass, "pass", vec![running(xcode, Protected)]),
        ("repeat", vec![entry(ssh, Protected), entry(sign, Protected), entry(ssh, Protected), entry(sign, Protected)],
            0, pass, "pass", vec![running(ssh, Protected), running(sign, Protected)]),
        ("process table", vec![entry("/usr/bin/pgrep", Protected)], 0, pass, "pass", vec![]),
        ("unannounced", vec![entry("/opt/tool/bin/helper", NotInjected)], 0, pass, "pass",
            vec![running("/opt/tool/bin/helper", NotInjected)]),
        ("mixed", vec![entry(ssh, Protected), entry("bin/sync", ReadLost), entry(ssh, ReadLost)], 0, pass, "pass",
            vec![running(ssh, Protected), running("bin/sync", ReadLost), running(ssh, ReadLost)]),
        ("none", vec![], 0, pass, "pass", vec![]),
    ] {
        let trace = Traced { unseen, code: Some(code), output: output.into(), ..Default::default() };
        let seen = RefCell::new(Vec::new());
        let faults = RefCell::new(Vec::new());
        let result = run(trace, &|entry| seen.borrow_mut().push(entry), &|msg| faults.borrow_mut().push(msg.to_owned())).unwrap();
        assert_eq!(result.outcome, outcome, "{row}");
        assert!(faults.into_inner().is_empty(), "{row}");
        assert_eq!(seen.into_inner(), expected, "{row}");
    }
}

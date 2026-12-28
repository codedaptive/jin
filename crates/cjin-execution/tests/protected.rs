// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::{protected_untraced, RunError, TestRun};
use cjin_tracer::Traced;
use std::{cell::RefCell, path::Path};
use tracer_fake::Fake;

fn run(trace: Traced, protected: &dyn Fn(&str), faulted: &dyn Fn(&str)) -> Result<TestRun, RunError> {
    let top = Path::new(".");
    let ctx = Execution {
        config: &Default::default(),
        tracer: &Fake::new([trace]),
        evaluator: &Evaluator::new(top).set_up().unwrap(),
        state: top,
        tools: None,
        events: Some(&|_| Default::default()),
        tracked: &Default::default(),
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command {
        program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
        args: vec![], cwd: top.into(), env: vec![], rows: vec![],
        graph: None, quiet: None, grace: std::time::Duration::ZERO,
        untracked: Vec::new(), rewrites: None,
    };
    execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), protected, &|_| {}, faulted).map_err(|refused| refused.error)
}

#[test]
fn protected_programs_preserve_the_verdict_and_report_each_name_once() {
    let ssh = "/usr/bin/ssh-keygen (cannot prepare traced copy: code signature has entitlements) (Protected)";
    let xcrun = "/usr/bin/xcrun (the signed copy did not load the tracer) (Protected)";
    let xcode = "/Applications/Xcode-beta.app/Contents/Developer/usr/bin/xcodebuild (Protected)";
    let pass = "1 passed in 0.01s";
    for (row, entries, code, output, expected, fault, names) in [
        ("copy", vec![ssh], 0, pass, "pass", None, vec!["/usr/bin/ssh-keygen"]),
        ("copy failure verdict", vec![ssh], 1, "1 failed in 0.01s", "fail", None, vec!["/usr/bin/ssh-keygen"]),
        ("signed", vec![xcrun], 0, pass, "pass", None, vec!["/usr/bin/xcrun"]),
        ("hardened", vec![xcode], 0, pass, "pass", None, vec!["/Applications/Xcode-beta.app/Contents/Developer/usr/bin/xcodebuild"]),
        ("repeat", vec![ssh, "/usr/bin/ssh-keygen (the program changed during the run) (Protected)", "/usr/bin/codesign (Protected)", "/usr/bin/codesign (Protected)"], 0, pass,
            "pass", None, vec!["/usr/bin/codesign", "/usr/bin/ssh-keygen"]),
        ("process table", vec!["/usr/bin/pgrep (Protected)"], 0, pass, "pass", None, vec![]),
        ("unannounced", vec!["/opt/tool/bin/helper (NotInjected)"], 0, pass, "pass", Some("helper (NotInjected)"), vec![]),
        ("mixed", vec!["/usr/bin/ssh-keygen (Protected)", "bin/sync (ReadLost)"], 0, pass, "pass", Some("bin/sync (ReadLost)"), vec!["/usr/bin/ssh-keygen"]),
        ("none", vec![], 0, pass, "pass", None, vec![]),
    ] {
        let trace = Traced {
            unseen: entries.into_iter().map(String::from).collect(),
            code: Some(code), output: output.into(), ..Default::default()
        };
        let seen = RefCell::new(Vec::new());
        let faults = RefCell::new(Vec::new());
        let result = run(trace, &|name| seen.borrow_mut().push(name.to_owned()), &|msg| faults.borrow_mut().push(msg.to_owned())).unwrap();
        assert_eq!(result.outcome, expected, "{row}");
        match (fault, faults.into_inner().as_slice()) {
            (None, []) => {}
            (Some(cause), [message]) => {
                assert!(message.contains(cause) && !message.contains("ssh-keygen"), "{row}: {message}");
            }
            other => panic!("{row}: {other:?}"),
        }
        let seen = seen.into_inner();
        assert_eq!(seen, names, "{row}");
        match protected_untraced(seen.iter().map(String::as_str)) {
            Some(line) => assert!(line.contains("not observed") && names.iter().all(|n| line.matches(n).count() == 1), "{row}: {line}"),
            None => assert!(names.is_empty(), "{row}"),
        }
    }
}

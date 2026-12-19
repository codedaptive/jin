// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::{protected_untraced, RunError, TestRun};
use cjin_tracer::Traced;
use std::{cell::RefCell, path::Path};
use tracer_fake::Fake;

static LINE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn run(trace: Traced, protected: &dyn Fn(&str)) -> Result<TestRun, RunError> {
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
    };
    execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), protected, &|_inputs_not_known| {}).map_err(|refused| refused.error)
}

#[test]
fn protected_programs_preserve_the_verdict_and_report_each_name_once() {
    let _line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let ssh = "/usr/bin/ssh-keygen (cannot prepare traced copy: code signature has entitlements) (Protected)";
    let xcrun = "/usr/bin/xcrun (the signed copy did not load the tracer) (Protected)";
    let xcode = "/Applications/Xcode-beta.app/Contents/Developer/usr/bin/xcodebuild (Protected)";
    let pass = "1 passed in 0.01s";
    for (row, entries, code, output, expected, names) in [
        ("copy", vec![ssh], 0, pass, "pass", vec!["/usr/bin/ssh-keygen"]),
        ("copy failure verdict", vec![ssh], 1, "1 failed in 0.01s", "fail", vec!["/usr/bin/ssh-keygen"]),
        ("signed", vec![xcrun], 0, pass, "pass", vec!["/usr/bin/xcrun"]),
        ("hardened", vec![xcode], 0, pass, "pass", vec!["/Applications/Xcode-beta.app/Contents/Developer/usr/bin/xcodebuild"]),
        ("repeat", vec![ssh, "/usr/bin/ssh-keygen (the program changed during the run) (Protected)", "/usr/bin/codesign (Protected)", "/usr/bin/codesign (Protected)"], 0, pass,
            "pass", vec!["/usr/bin/codesign", "/usr/bin/ssh-keygen"]),
        ("process table", vec!["/usr/bin/pgrep (Protected)"], 0, pass, "pass", vec![]),
        ("unannounced", vec!["/opt/tool/bin/helper (NotInjected)"], 0, pass, "pass", vec![]),
        ("mixed", vec!["/usr/bin/ssh-keygen (Protected)", "bin/sync (ReadLost)"], 0, pass, "pass", vec!["/usr/bin/ssh-keygen"]),
        ("none", vec![], 0, pass, "pass", vec![]),
    ] {
        let trace = Traced {
            unseen: entries.iter().map(|entry| (*entry).to_string()).collect(),
            code: Some(code), output: output.into(), ..Default::default()
        };
        let seen = RefCell::new(Vec::new());
        let result = run(trace, &|name| seen.borrow_mut().push(name.to_owned()));
        assert!(matches!(&result, Ok(run) if run.outcome == expected), "{row}: {result:?}");
        let fault_line = cjin_runner::take_tracer_fault_line();
        match row {
            "unannounced" | "mixed" => {
                let line = fault_line.unwrap();
                let entry = if row == "unannounced" { "/opt/tool/bin/helper (NotInjected)" } else { "bin/sync (ReadLost)" };
                assert!(line.contains("p:test") && line.contains(entry), "{line}");
                assert!(entries.iter().filter(|entry| entry.contains("Protected")).all(|entry| !line.contains(entry)), "{line}");
            }
            _ => assert!(fault_line.as_deref().is_none_or(|line| entries.iter().all(|entry| !line.contains(entry))), "{row}: {fault_line:?}"),
        }
        let seen = seen.into_inner();
        assert_eq!(seen, names, "{row}");
        match protected_untraced(seen.iter().map(String::as_str)) {
            Some(line) => assert!(line.contains("not observed") && names.iter().all(|n| line.matches(n).count() == 1), "{row}: {line}"),
            None => assert!(names.is_empty(), "{row}"),
        }
    }
}

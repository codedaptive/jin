// codechi:test zut
use super::{execute, Command, Execution, RunError, TestCase, TestKind};
use cjin_rows::{ReadRows, Row, RowSource, WT};
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tracer_fake::Fake;

struct Source {
    untracked: Vec<String>,
}

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows {
            rows: vec![Row::new(WT, "bin/codeteam-land", "absent")],
            untracked: self.untracked.clone(),
            outputs: BTreeSet::new(),
        }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

fn classify_run(
    code: i32, output: &str, untracked: Vec<String>, trace: Traced,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>) {
    let tracer = Fake::new([Traced {
        code: Some(code), output: output.into(), reads: ["/repo/bin/codeteam-land".into()].into(),
        ..trace
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { untracked },
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
    };
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), cases: 1, args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
    };
    let faults = std::cell::RefCell::new(Vec::new());
    let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {}, &|fault| {
        faults.borrow_mut().push(fault.to_owned());
    });
    (result, faults.into_inner())
}

#[test]
fn a_classify_fault_ends_only_a_pass_or_no_result() {
    let fault = "p:test started /repo/prog, whose dep-info is gone";
    let fatal = RunError::Fatal(format!("4:{fault}"));
    for (code, output, expected, notes) in [
        (0, "1 passed in 0.01s", Err(&fatal), vec![]),
        (1, "1 failed in 0.01s", Ok("fail"), vec![fault]),
        (1, "1 error in 0.01s", Ok("error"), vec![fault]),
        (4, "ERROR: not found: test.py::test", Err(&fatal), vec![]),
    ] {
        let (result, faults) = classify_run(code, output, vec![], Traced::default(), |trace| {
            *trace.fault = Some(fault.into());
            Ok(())
        });
        let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|r| &r.error);
        assert_eq!(actual, expected, "{output}");
        assert_eq!(faults, notes, "{output}");
    }
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    for (reason, code, output, untracked) in [
        ("untracked input", 0, "1 passed in 0.01s", vec!["other".into()]),
        ("missing test", 4, "ERROR: not found: test.py::test", vec![]),
        ("deselected test", 5, "1 deselected in 0.00s", vec![]),
    ] {
        let refused = classify_run(code, output, untracked, Traced::default(), |_| Ok(())).0.unwrap_err();
        assert!(matches!(refused.error, RunError::Pending { .. }), "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

#[test]
fn execute_keeps_results_beside_a_tracer_fault_and_holds_only_on_edit() {
    let unseen = "child (ReadLost)";
    assert_eq!(cjin_tracer::accepted_unseen(unseen), None);
    let mut failed = Vec::new();
    for (label, code, output) in [
        ("pass", 0, "1 passed in 0.01s"),
        ("fail", 1, "1 failed in 0.01s"),
        ("error", 1, "1 error in 0.01s"),
        ("edited", 0, "1 passed in 0.01s"),
        ("unseen pass", 0, "1 passed in 0.01s"),
        ("unseen fail", 1, "1 failed in 0.01s"),
        ("unseen error", 1, "1 error in 0.01s"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let trace = Traced {
                unseen: if label.starts_with("unseen") { vec![unseen.into()] } else { vec![] },
                ..Default::default()
            };
            let (result, faults) = classify_run(code, output, vec![], trace, |inputs| {
                if label == "edited" { *inputs.changed = Some("src/x.py".into()); }
                Ok(())
            });
            let result = result.as_ref().map_err(|refused| &refused.error);
            if label == "edited" {
                assert!(matches!(result, Err(RunError::Pending {
                    tree_changed: true, tracer_fault: false, retry_on_change: Some(_), message, ..
                }) if message == &cjin_rows::changed_while("src/x.py", "p:test")), "{label}: {result:?}");
                return;
            }
            let run = result.unwrap();
            if let Some(expected) = label.strip_prefix("unseen ") {
                assert_eq!(run.outcome, expected, "{label}");
                assert!(matches!(faults.as_slice(), [fault] if fault.contains(unseen) && !fault.contains("left child")),
                    "{label}: {faults:?}");
            } else {
                assert_eq!(run.outcome, label);
                assert!(faults.is_empty(), "{label}: {faults:?}");
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

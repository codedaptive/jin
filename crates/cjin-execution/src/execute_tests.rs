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
    code: i32, output: &str, untracked: Vec<String>,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> Box<super::Refused> {
    let tracer = Fake::new([Traced {
        code: Some(code), output: output.into(), reads: ["/repo/bin/codeteam-land".into()].into(),
        ..Default::default()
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
    execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {}).unwrap_err()
}

#[test]
fn a_classify_fault_is_a_tool_fault_never_pending() {
    let refused = classify_run(0, "1 passed in 0.01s", vec![], |trace| {
        *trace.fault = Some("p:test started /repo/prog, whose dep-info is gone".into());
        Ok(())
    });
    assert_eq!(refused.error, RunError::Fatal("4:p:test started /repo/prog, whose dep-info is gone".into()));
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    for (reason, code, output, untracked) in [
        ("untracked input", 0, "1 passed in 0.01s", vec!["other".into()]),
        ("missing test", 4, "ERROR: not found: test.py::test", vec![]),
        ("deselected test", 5, "1 deselected in 0.00s", vec![]),
    ] {
        let refused = classify_run(code, output, untracked, |_| Ok(()));
        assert!(matches!(refused.error, RunError::Pending { .. }), "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

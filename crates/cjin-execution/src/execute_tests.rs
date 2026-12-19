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

#[test]
fn execute_told_quiet_run_is_not_a_startup_fault() {
    let tracer = Fake::new([Traced {
        told: true, code: None, unseen: vec!["suite (TracerCannotStart)".into()], ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { untracked: vec![] },
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
    };
    let case = TestCase {
        id: "c:test".into(), runner: "c".into(),
        kind: TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
    };
    let command = Command {
        program: "suite".into(), cases: 2, args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, quiet: Some(Duration::from_secs(1)), grace: Duration::ZERO,
    };
    let why = match execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}) {
        Ok(run) => run.why,
        Err(refused) => match refused.error {
            RunError::Bounded { message, .. } => message,
            error => panic!("unexpected refusal: {error:?}"),
        },
    };
    assert!(cjin_runner::ended_by_stop(&why), "{why}");
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    use RunError::{Gone, Pending};
    for (reason, code, output, untracked, expected) in [
        ("untracked input", Some(0), "1 passed in 0.01s", vec!["other".into()], "pending"),
        ("missing test", Some(4), "ERROR: not found: test.py::test", vec![], "gone"),
        ("deselected test", Some(5), "1 deselected in 0.00s", vec![], "gone"),
        ("told to stop", None, "", vec![], "told"),
    ] {
        let tracer = Fake::new([Traced {
            code, told: code.is_none(), output: output.into(), reads: ["/repo/bin/codeteam-land".into()].into(),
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
        let refused = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}).unwrap_err();
        assert!(match (expected, &refused.error) {
            ("pending", Pending { .. }) | ("gone", Gone { .. }) => true,
            ("told", RunError::Bounded { message, .. }) => cjin_runner::ended_by_stop(message),
            _ => false,
        }, "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

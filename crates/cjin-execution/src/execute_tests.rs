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
fn execute_keeps_results_without_a_trace() {
    use std::cell::RefCell;
    for (code, over_limit, untracked, unseen, scans, expected, faults, programs) in [
        (Some(1), false, vec![], vec!["test (TracerCannotStart)"], Ok(()), Ok("fail"), vec!["test (TracerCannotStart)"], vec![]),
        (Some(1), false, vec![], vec!["echo (TraceForbidden)"], Ok(()), Ok("fail"), vec![], vec!["echo"]),
        (Some(1), false, vec![], vec![], Err("cannot read pytest scans: gone".into()), Ok("fail"),
            vec!["python (cannot read pytest scans: gone)"], vec![]),
        (None, true, vec![], vec!["test (TracerCannotStart)"], Ok(()), Ok("error"), vec!["test (TracerCannotStart)"], vec![]),
        (Some(1), false, vec!["other".into()], vec!["test (TracerCannotStart)"], Ok(()), Err("Pending"),
            vec!["test (TracerCannotStart)"], vec![]),
    ] {
        let tracer = Fake::new([Traced {
            code, over_limit, output: "1 failed in 0.01s".into(), unseen: unseen.into_iter().map(String::from).collect(),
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
        let protected = RefCell::new(Vec::new());
        let untraced = RefCell::new(Vec::new());
        let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| scans,
            &|program| protected.borrow_mut().push(program.to_owned()),
            &|entry| untraced.borrow_mut().push(entry.to_owned()));
        let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|e| match &e.error {
            RunError::Pending { .. } => "Pending",
            other => panic!("{other:?}"),
        });
        assert_eq!(actual, expected);
        assert_eq!(untraced.into_inner(), faults, "{expected:?}");
        assert_eq!(protected.into_inner(), programs);
    }
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    for (reason, code, output, untracked) in [
        ("untracked input", 0, "1 passed in 0.01s", vec!["other".into()]),
        ("missing test", 4, "ERROR: not found: test.py::test", vec![]),
        ("deselected test", 5, "1 deselected in 0.00s", vec![]),
    ] {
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
        let refused = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}).unwrap_err();
        assert!(matches!(refused.error, RunError::Pending { .. }), "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

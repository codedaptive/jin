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
    cases: usize, code: i32, output: &str, untracked: Vec<String>,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>) {
    let tracer = Fake::new([Traced {
        code: Some(code), output: output.into(), reads: ["/repo/bin/codeteam-land".into()].into(),
        ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &["src/a.rs".into(), "docs/b.md".into()].into(), evaluator: &Source { untracked },
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
    };
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), cases, args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
    };
    let notes = std::cell::RefCell::new(Vec::new());
    let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {}, &|note| {
        notes.borrow_mut().push(note.to_owned());
    });
    (result, notes.into_inner())
}

#[test]
fn unknown_inputs_keep_the_result_and_cover_every_tracked_file() {
    let note = "/repo/prog (inputs not known): p:test";
    for (cases, code, output, unknown, expected, notes) in [
        (1, 0, "1 passed in 0.01s", true, "pass", vec![note]),
        (1, 1, "1 failed in 0.01s", true, "fail", vec![note]),
        (1, 1, "1 error in 0.01s", true, "error", vec![note]),
        (2, 0, "1 passed in 0.01s", true, "pass", vec![note]),
        (1, 0, "1 passed in 0.01s", false, "pass", vec![]),
    ] {
        let (result, named) = classify_run(cases, code, output, vec![], |trace| {
            *trace.inputs_not_known = unknown.then(|| note.into());
            Ok(())
        });
        let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|r| &r.error);
        assert_eq!(actual, Ok(expected), "{cases}: {output}");
        assert_eq!(named, notes, "{cases}: {output}");
        let run = result.map_err(|r| r.error).unwrap();
        for file in ["src/a.rs", "docs/b.md"] {
            let row = Row::new(WT, file, "fixed");
            assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), unknown, "{file}: {output}");
            assert!(!run.rows.contains(&row));
        }
    }
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    for (reason, code, output, untracked) in [
        ("untracked input", 0, "1 passed in 0.01s", vec!["other".into()]),
        ("missing test", 4, "ERROR: not found: test.py::test", vec![]),
        ("deselected test", 5, "1 deselected in 0.00s", vec![]),
    ] {
        let refused = classify_run(1, code, output, untracked, |_| Ok(())).0.unwrap_err();
        assert!(matches!(refused.error, RunError::Pending { .. }), "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

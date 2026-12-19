// codechi:test zut
use super::{execute, Command, Execution, RunError, TestCase, TestKind};
use cjin_rows::{ReadRows, Row, RowSource, ABSENT, OUT, WT};
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tracer_fake::Fake;

#[derive(Default)]
pub(crate) struct Source {
    top: PathBuf,
    declared: Vec<PathBuf>,
    untracked: Vec<String>,
    reads: Vec<Row>,
    pub(crate) listed: Vec<Row>,
    changed: BTreeSet<String>,
    now_hash: BTreeMap<String, String>,
}

impl RowSource for Source {
    fn top(&self) -> &Path { &self.top }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { self.declared.iter().any(|entry| path.starts_with(entry)) }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { self.listed.clone() }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows {
            rows: self.reads.clone(),
            untracked: self.untracked.clone(),
            outputs: BTreeSet::new(),
        }
    }
    fn changed_since(&self, rows: &[Row], _: SystemTime) -> Option<String> {
        rows.iter().find(|row| self.changed.contains(&row.name)
            || self.now_hash.get(&row.name).is_some_and(|hash| *hash != row.hash)).map(|row| row.name.clone())
    }
}

#[test]
fn execute_told_quiet_run_is_not_a_startup_fault() {
    let tracer = Fake::new([Traced {
        told: true, code: None, unseen: vec!["suite (TracerCannotStart)".into()], ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { top: "/repo".into(), ..Default::default() },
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
    let why = match execute(&ctx, &case, &crate::Begun { started: SystemTime::UNIX_EPOCH, outside: vec![] }, command, |_| Ok(()), &|_| {}, &|_| {}) {
        Ok(run) => run.why,
        Err(refused) => match refused.error {
            RunError::Bounded { message, .. } => message,
            error => panic!("unexpected refusal: {error:?}"),
        },
    };
    assert!(cjin_runner::ended_by_stop(&why), "{why}");
}

#[test]
fn execute_refuses_a_run_whose_declared_outside_file_changed() {
    const MODEL: &str = "/outside/model.bin";
    const LIB: &str = "/elsewhere/lib.dylib";
    let mut mismatches = Vec::new();
    for (label, reads, changed, unseen, pending, outside, now) in [
        ("edited", vec![Row::new(OUT, MODEL, "fixed")], Some(MODEL), vec![], true),
        ("created", vec![Row::new(OUT, MODEL, ABSENT)], Some(MODEL), vec![], true),
        ("unchanged", vec![Row::new(OUT, MODEL, "fixed")], None, vec![], false),
        ("undeclared read", vec![Row::new(OUT, LIB, "fixed")], Some(LIB), vec![], false),
        ("compiler", vec![], Some("/usr/bin/cc"), vec!["/usr/bin/cc (Protected)".into()], false),
        ("utility", vec![], Some("/usr/bin/true"), vec!["/usr/bin/true (Protected)".into()], false),
    ].into_iter().map(|(label, reads, changed, unseen, pending)| {
        (label, reads, changed, unseen, pending, vec![], vec![])
    }).chain([
        ("removed mid-run", vec![Row::new(OUT, MODEL, ABSENT)], None, vec![], true,
            vec![Row::new(OUT, MODEL, "before")], vec![(MODEL, ABSENT)]),
        ("same-mtime rewrite", vec![Row::new(OUT, MODEL, "after")], None, vec![], true,
            vec![Row::new(OUT, MODEL, "before")], vec![(MODEL, "after")]),
        ("file added under read folder", vec![Row::new(OUT, MODEL, "m")], None, vec![], true,
            vec![Row::new(OUT, "/outside", "n1"), Row::new(OUT, MODEL, "m")],
            vec![("/outside", "n2"), (MODEL, "m")]),
        ("unread folder changed", vec![Row::new(OUT, MODEL, "m")], None, vec![], false,
            vec![Row::new(OUT, "/other", "n1")], vec![("/other", "n2")]),
        ("unchanged snapshot", vec![Row::new(OUT, MODEL, "m")], None, vec![], false,
            vec![Row::new(OUT, MODEL, "m")], vec![(MODEL, "m")]),
    ]) {
        let source = Source {
            top: "/repo".into(), declared: vec!["/outside".into(), "/other".into()], reads,
            changed: changed.into_iter().map(str::to_owned).collect(),
            now_hash: now.into_iter().map(|(name, hash)| (name.into(), hash.into())).collect(),
            ..Default::default()
        };
        let tracer = Fake::new([Traced {
            code: Some(0), output: "1 passed in 0.01s".into(), unseen, ..Default::default()
        }]);
        let ctx = Execution {
            config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
            state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
        };
        let case = TestCase {
            id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
        };
        let command = Command {
            program: "python".into(), cases: 1, args: vec![], cwd: "/repo".into(), env: vec![],
            rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        };
        match execute(&ctx, &case, &crate::Begun { started: SystemTime::UNIX_EPOCH, outside }, command, |_| Ok(()), &|_| {}, &|_| {}) {
            Err(refused) if pending => {
                if !matches!(refused.error, RunError::Pending { tree_changed: true, retry_on_change: None, .. }) {
                    mismatches.push(format!("{label}: {:?}", refused.error));
                }
            }
            Ok(_) if !pending => {}
            Err(refused) => mismatches.push(format!("{label}: {:?}", refused.error)),
            Ok(_) => mismatches.push(format!("{label}: expected a pending run")),
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

fn classify_run(
    cases: usize, code: Option<i32>, output: &str, untracked: Vec<String>,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>) {
    let tracer = Fake::new([Traced {
        code, told: code.is_none(), output: output.into(), reads: ["/repo/bin/codeteam-land".into()].into(),
        ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &["src/a.rs".into(), "docs/b.md".into()].into(), evaluator: &Source {
            top: "/repo".into(), untracked, reads: vec![Row::new(WT, "bin/codeteam-land", "absent")],
            listed: vec![Row::new(cjin_rows::LIST, "", "fixed"), Row::new(cjin_rows::LIST, "src", "fixed"),
                Row::new(cjin_rows::LIST, "docs", "fixed")],
            ..Default::default()
        },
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
    let result = execute(&ctx, &case, &crate::Begun {
        started: SystemTime::UNIX_EPOCH, outside: vec![Row::new(OUT, "/outside/model.bin", "fixed")],
    }, command, classify, &|_| {}, &|note| {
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
        let (result, named) = classify_run(cases, Some(code), output, vec![], |trace| {
            if unknown { trace.inputs_not_known.push(note.into()); }
            Ok(())
        });
        let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|r| &r.error);
        assert_eq!(actual, Ok(expected), "{cases}: {output}");
        assert_eq!(named, notes, "{cases}: {output}");
        let run = result.map_err(|r| r.error).unwrap();
        for (kind, file) in [
            (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, ""), (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
            (OUT, "/outside/model.bin"),
        ] {
            let row = Row::new(kind, file, "fixed");
            assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), unknown, "{file}: {output}");
            assert!(!run.rows.contains(&row));
        }
    }
}

#[test]
fn execute_keeps_worktree_reads_on_refusal() {
    use RunError::{Gone, Pending};
    for (reason, code, output, untracked, unknown, expected) in [
        ("untracked input", Some(0), "1 passed in 0.01s", vec!["other".into()], false, "pending"),
        ("unknown and untracked", Some(0), "1 passed in 0.01s", vec!["other".into()], true, "pending"),
        ("missing test", Some(4), "ERROR: not found: test.py::test", vec![], false, "gone"),
        ("unknown and missing", Some(4), "ERROR: not found: test.py::test", vec![], true, "gone"),
        ("deselected test", Some(5), "1 deselected in 0.00s", vec![], false, "gone"),
        ("told to stop", None, "", vec![], false, "told"),
    ] {
        let (result, named) = classify_run(1, code, output, untracked, |trace| {
            if unknown { trace.inputs_not_known.push("/repo/prog (inputs not known): p:test".into()); }
            Ok(())
        });
        assert!(named.is_empty(), "{reason}: {named:?}");
        let refused = result.unwrap_err();
        assert!(match (expected, &refused.error) {
            ("pending", Pending { .. }) | ("gone", Gone { .. }) => true,
            ("told", RunError::Bounded { message, .. }) => cjin_runner::ended_by_stop(message),
            _ => false,
        }, "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

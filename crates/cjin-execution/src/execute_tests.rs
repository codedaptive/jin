// codechi:test zut
use super::{execute, Command, Execution, RunError, TestCase};
use cjin_cases::TestKind;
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
    env: BTreeMap<String, String>,
    changed: BTreeSet<String>,
}

impl RowSource for Source {
    fn top(&self) -> &Path { &self.top }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, path: &Path) -> bool { self.declared.iter().any(|entry| path.starts_with(entry)) }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        let hash = match kind {
            cjin_rows::ENV => self.env.get(name).map_or("fixed", String::as_str),
            _ => "fixed",
        };
        Row::new(kind, name, hash)
    }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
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
        rows.iter().find(|row| self.changed.contains(&row.name)).map(|row| row.name.clone())
    }
}

#[test]
fn execute_told_quiet_run_is_not_a_startup_fault() {
    let tracer = Fake::new([Traced {
        told: true, code: None, unseen: vec!["suite (TracerCannotStart)".into()], ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { top: "/repo".into(), ..Default::default() },
        state: Path::new("/state"), tracer: &tracer, events: None,
    };
    let case = TestCase {
        id: "c:test".into(), runner: "c".into(),
        kind: TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
    };
    let command = Command {
        program: "suite".into(), tests: vec![], cases: 2, args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, quiet: Some(Duration::from_secs(1)), grace: Duration::ZERO,
        untracked: Vec::new(),
    };
    let why = match execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}) {
        Ok(run) => run.why,
        Err(refused) => match refused.error {
            RunError::Bounded { message, .. } => message,
            error => panic!("unexpected refusal: {error:?}"),
        },
    };
    assert!(cjin_runner::ended_by_stop(&why), "{why}");
}

#[test]
#[cfg(target_os = "macos")]
fn execute_marks_a_test_run_so_the_system_tools_it_starts_run_as_themselves() {
    for (label, mut env) in [
        ("no marker", vec![]),
        ("a command's own value", vec![
            ("JIN_SYSTEM_TOOLS".to_owned(), "cc:ld".to_owned()),
            ("JIN_BUILT".to_owned(), "/other".to_owned()),
        ]),
    ] {
        env.push(("CARGO_TARGET_DIR".into(), "/repo".into()));
        let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
        let ctx = Execution {
            config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { top: "/repo".into(), ..Default::default() },
            state: Path::new("/state"), tracer: &tracer, events: None,
        };
        let case = TestCase { id: "r:test".into(), runner: "r".into(), kind: TestKind::Pytest { node: "test.py::test".into() } };
        let command = Command {
            program: "suite".into(), tests: vec![], cases: 1, args: vec![], cwd: "/repo".into(), env,
            rows: vec![], graph: None, quiet: None, grace: Duration::ZERO, untracked: Vec::new(),
        };
        execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}).map_err(|r| r.error).unwrap();
        let calls = tracer.calls.lock().unwrap();
        for (key, expected) in [("JIN_SYSTEM_TOOLS", "*"), ("JIN_BUILT", "/repo:/state")] {
            let values: Vec<_> = calls[0].env.iter().filter(|(name, _)| name == key)
                .map(|(_, value)| value.as_str()).collect();
            assert_eq!(values, [expected], "{label}: {key}");
        }
    }
}

#[test]
#[cfg(target_os = "macos")]
fn execute_names_an_unjoinable_built_folder_once_and_covers_every_tracked_file() {
    let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::from(["a.py".into()]),
        evaluator: &Source { top: "/re:po".into(), ..Default::default() },
        state: Path::new("/state"), tracer: &tracer, events: None,
    };
    let case = TestCase { id: "r:test".into(), runner: "r".into(), kind: TestKind::Pytest { node: "test.py::test".into() } };
    let command = Command {
        program: "suite".into(), tests: vec!["r:test".into()], cases: 1, args: vec![], cwd: "/re:po".into(),
        env: vec![("JIN_BUILT".into(), "/other".into())], rows: vec![], graph: None, quiet: None,
        grace: Duration::ZERO, untracked: Vec::new(),
    };
    let notes = std::cell::RefCell::new(Vec::new());
    let run = execute(
        &ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {},
        &|note| notes.borrow_mut().push(note.to_owned()), &|_| {},
    ).map_err(|r| r.error).unwrap();
    let calls = tracer.calls.lock().unwrap();
    let env = &calls[0].env;
    assert!(env.iter().any(|(key, value)| key == "JIN_SYSTEM_TOOLS" && value == "*"));
    assert!(!env.iter().any(|(key, _)| key == "JIN_BUILT"));
    assert_eq!(notes.into_inner(), [
        "/re:po (inputs not known: JIN_BUILT cannot hold this folder): results cover every tracked file for r:test",
    ]);
    assert!(run.group.unwrap().2.contains(&Row::new(WT, "a.py", "fixed")));
}

#[test]
fn execute_treats_an_unseen_rustdoc_as_unknown_doc_test_inputs() {
    const NOTE: &str = "r:doc (inputs not known): results cover every tracked file";
    const TEMP: &str = "/tmp/rustdoctestAB";
    for (label, kind, entry, created, expected_notes, expected_protected, expect_fault) in [
        ("rustdoc not injected", "doc", "/tc/bin/rustdoc (NotInjected)", vec![], vec![NOTE], vec![], false),
        ("rustdoc protected", "doc", "/tc/bin/rustdoc (Protected)", vec![], vec![NOTE], vec![], false),
        ("another program not injected", "doc", "/tc/bin/clang-tidy (NotInjected)", vec![], vec![], vec![], true),
        ("clang protected", "doc", "/tc/bin/clang-tidy (Protected)", vec![], vec![], vec!["/tc/bin/clang-tidy"], false),
        ("doctest binary not injected", "doc", "/tmp/rustdoctestAB/rust_out (NotInjected)", vec![TEMP], vec![NOTE], vec![], true),
        ("doctest binary read lost", "doc", "/tmp/rustdoctestAB/rust_out (ReadLost)", vec![TEMP], vec![NOTE], vec![], true),
        ("origin unknown outside a doc run", "test", "/tmp/rustdoctestAB/rust_out (OriginUnknown)", vec![], vec![], vec![], false),
        ("unresolvable created folder", "doc", "/tmp/rustdoctestAB/rust_out (OriginUnknown)", vec![], vec![NOTE], vec![], true),
        ("tool lost in a doc run", "doc", "/opt/bin/cargo (ReadLost)", vec![TEMP], vec![], vec![], true),
        ("same binary outside a doc run", "test", "/tmp/x/rust_out (NotInjected)", vec!["/tmp/x"], vec![], vec![], true),
    ] {
        let tracer = Fake::new([Traced {
            code: Some(0), output: "1 passed in 0.01s".into(), unseen: vec![entry.into()],
            created: created.into_iter().map(Into::into).collect(), ..Default::default()
        }]);
        let ctx = Execution {
            config: &Default::default(), tracked: &BTreeSet::from(["a.rs".into()]),
            evaluator: &Source { top: "/repo".into(), ..Default::default() },
            state: Path::new("/state"), tracer: &tracer, events: None,
        };
        let case = TestCase {
            id: format!("r:{kind}"), runner: "r".into(),
            kind: TestKind::Cargo { root: ".".into(), kind: kind.into(), target: "suite".into(), name: kind.into() },
        };
        let command = Command {
            program: "cargo".into(), tests: vec![case.id.clone()], cases: 1, args: vec![], cwd: "/repo".into(), env: vec![],
            rows: vec![], graph: None, quiet: None, grace: Duration::ZERO, untracked: Vec::new(),
        };
        let notes = std::cell::RefCell::new(Vec::new());
        let faults = std::cell::RefCell::new(Vec::new());
        let protected = std::cell::RefCell::new(Vec::new());
        let run = execute(
            &ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()),
            &|program| protected.borrow_mut().push(program.to_owned()),
            &|note| notes.borrow_mut().push(note.to_owned()), &|fault| faults.borrow_mut().push(fault.to_owned()),
        ).map_err(|r| r.error).expect(label);
        let faults = faults.into_inner();
        assert_eq!(notes.into_inner(), expected_notes, "{label}: {faults:?}");
        assert_eq!(protected.into_inner(), expected_protected, "{label}");
        if expect_fault {
            assert!(matches!(faults.as_slice(), [line] if line.contains(entry)), "{label}: {faults:?}");
        } else {
            assert!(faults.is_empty(), "{label}: {faults:?}");
        }
        if !expected_notes.is_empty() {
            assert!(run.group.expect(label).2.contains(&Row::new(WT, "a.rs", "fixed")), "{label}");
        }
    }
}

#[test]
fn execute_carries_and_inherits_caller_env() {
    let mut failed = Vec::new();
    for (label, kind, expected) in [
        (
            "cargo", TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
            vec![Row::new(cjin_rows::ENV, "FEATURE", "digest-a"), Row::new(cjin_rows::ENV, "SSH_AUTH_SOCK", "digest-b")],
        ),
        (
            "pytest", TestKind::Pytest { node: "test.py::test".into() },
            vec![Row::new(cjin_rows::ENV, "FEATURE", "digest-a"), Row::new(cjin_rows::ENV, "SSH_AUTH_SOCK", "digest-b")],
        ),
    ] {
        let result = std::thread::spawn(move || {
            let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
            let config = cjin_cases::JinConfig { caller_env: vec!["FEATURE".into(), "SSH_AUTH_SOCK".into()], ..Default::default() };
            let ctx = Execution {
                config: &config, tracked: &BTreeSet::new(), evaluator: &Source {
                    top: "/repo".into(),
                    env: [("FEATURE".into(), "digest-a".into()), ("SSH_AUTH_SOCK".into(), "digest-b".into())].into(),
                    ..Default::default()
                },
                state: Path::new("/state"), tracer: &tracer, events: None,
            };
            let case = TestCase { id: "r:test".into(), runner: "r".into(), kind };
            let command = Command {
                program: "suite".into(), tests: vec![], cases: 1, args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, quiet: None, grace: Duration::ZERO, untracked: Vec::new(),
            };
            let run = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {})
                .map_err(|refused| refused.error).unwrap();
            assert_eq!(tracer.calls.lock().unwrap()[0].keep, ["FEATURE", "SSH_AUTH_SOCK"], "{label}");
            assert_eq!(run.rows.into_iter().filter(|row| row.kind == cjin_rows::ENV).collect::<Vec<_>>(), expected, "{label}");
        }).join();
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_refuses_a_run_whose_declared_outside_file_changed() {
    const MODEL: &str = "/outside/model.bin";
    const DATA: &str = "/outside/data";
    const LIB: &str = "/elsewhere/lib.dylib";
    let mut mismatches = Vec::new();
    const LOCK: &str = "Cargo.lock";
    const DECLARED_LOCK: &str = "decl/Cargo.lock";
    for (label, reads, changed, unseen, tracked, pending) in [
        ("edited", vec![Row::new(OUT, MODEL, "fixed")], &[MODEL][..], vec![], vec![], true),
        ("both edited", vec![Row::new(OUT, MODEL, "fixed"), Row::new(OUT, DATA, "fixed")],
            &[MODEL, DATA], vec![], vec![], true),
        ("created", vec![Row::new(OUT, MODEL, ABSENT)], &[MODEL], vec![], vec![], true),
        ("unchanged", vec![Row::new(OUT, MODEL, "fixed")], &[], vec![], vec![], false),
        ("undeclared read", vec![Row::new(OUT, LIB, "fixed")], &[LIB], vec![], vec![], false),
        ("compiler", vec![], &["/usr/bin/cc"], vec!["/usr/bin/cc (Protected)".into()], vec![], false),
        ("utility", vec![], &["/usr/bin/true"], vec!["/usr/bin/true (Protected)".into()], vec![], false),
        ("tracked lock gone", vec![Row::new(WT, LOCK, "older")], &[LOCK], vec![], vec![LOCK], false),
        ("untracked lock gone", vec![Row::new(WT, LOCK, "older")], &[LOCK], vec![], vec![], true),
        ("declared tracked lock gone", vec![Row::new(WT, DECLARED_LOCK, "older")], &[DECLARED_LOCK], vec![],
            vec![DECLARED_LOCK], true),
    ] {
        let source = Source {
            top: "/repo".into(), declared: vec!["/outside".into(), "/repo/decl/Cargo.lock".into()], reads,
            changed: changed.iter().copied().map(str::to_owned).collect(), ..Default::default()
        };
        let tracer = Fake::new([Traced {
            code: Some(0), output: "1 passed in 0.01s".into(), unseen, ..Default::default()
        }]);
        let tracked: BTreeSet<String> = tracked.into_iter().map(str::to_owned).collect();
        let ctx = Execution {
            config: &Default::default(), tracked: &tracked, evaluator: &source,
            state: Path::new("/state"), tracer: &tracer, events: None,
        };
        let case = TestCase {
            id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
        };
        let command = Command {
            program: "python".into(), tests: vec!["p:test".into()], cases: 1, args: vec![], cwd: "/repo".into(), env: vec![],
            rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
            untracked: Vec::new(),
        };
        match execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}) {
            Err(refused) if pending => {
                assert_eq!(refused.changed, changed, "{label}");
                assert!(matches!(refused.error, RunError::Pending { tree_changed: true, retry_on_change: None, .. }),
                    "{label}: {:?}", refused.error);
            }
            Ok(_) if !pending => {}
            Err(refused) => mismatches.push(format!("{label}: {:?}", refused.error)),
            Ok(_) => mismatches.push(format!("{label}: expected a pending run")),
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

fn classify_run(
    cases: usize, code: Option<i32>, output: &str, untracked: Vec<String>, trace: Traced,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>, Vec<String>, Vec<String>) {
    let mut traced = Traced { code, told: code.is_none() && !trace.over_limit, output: output.into(), ..trace };
    if traced.reads.is_empty() {
        traced.reads = ["/repo/bin/codeteam-land".into()].into();
    }
    let tracer = Fake::new([traced]);
    let ctx = Execution {
        config: &Default::default(), tracked: &["src/a.rs".into(), "docs/b.md".into()].into(), evaluator: &Source {
            top: "/repo".into(), untracked, reads: vec![Row::new(WT, "bin/codeteam-land", "absent")],
            ..Default::default()
        },
        state: Path::new("/state"), tracer: &tracer, events: None,
    };
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), tests: vec!["p:test".into()], cases, args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        untracked: Vec::new(),
    };
    let notes = std::cell::RefCell::new(Vec::new());
    let faults = std::cell::RefCell::new(Vec::new());
    let protected = std::cell::RefCell::new(Vec::new());
    let result = execute(
        &ctx, &case, SystemTime::UNIX_EPOCH, command, classify,
        &|program| protected.borrow_mut().push(program.to_owned()),
        &|note| notes.borrow_mut().push(note.to_owned()),
        &|fault| faults.borrow_mut().push(fault.to_owned()),
    );
    (result, notes.into_inner(), faults.into_inner(), protected.into_inner())
}

#[test]
fn unknown_inputs_keep_the_result_and_cover_every_tracked_file() {
    let note = "/repo/prog (inputs not known): p:test";
    let entry = "python (TracerCannotStart: could not make the scratch TMPDIR: No such file or directory (os error 2))";
    let fault = "p: tracer could not start: could not make the scratch TMPDIR: No such file or directory (os error 2); ran untraced, results cover every tracked file: p:test";
    let mut failed = Vec::new();
    for (cases, code, over_limit, output, unknown, unseen, expected, notes, expected_faults) in [
        (1, Some(0), false, "1 passed in 0.01s", true, None, "pass", vec![note], vec![]),
        (1, Some(1), false, "1 failed in 0.01s", true, None, "fail", vec![note], vec![]),
        (1, Some(1), false, "1 error in 0.01s", true, None, "error", vec![note], vec![]),
        (2, Some(0), false, "1 passed in 0.01s", true, None, "pass", vec![note], vec![]),
        (1, Some(0), false, "1 passed in 0.01s", false, None, "pass", vec![], vec![]),
        (1, Some(0), false, "1 passed in 0.01s", false, Some(entry), "pass", vec![], vec![fault]),
        (1, Some(1), false, "1 failed in 0.01s", false, Some(entry), "fail", vec![], vec![fault]),
        (1, None, true, "", false, Some(entry), "error", vec![], vec![fault]),
        (1, None, false, "", false, Some(entry), "bounded", vec![], vec![fault]),
        (1, Some(0), false, "1 passed in 0.01s", false, Some("python (TraceForbidden)"), "pass", vec![],
            vec!["p: tracer could not start: ptrace was refused; ran untraced, results cover every tracked file: p:test"]),
    ] {
        let trace = Traced { over_limit, unseen: unseen.into_iter().map(String::from).collect(), ..Default::default() };
        let (result, named, faults, protected) = classify_run(cases, code, output, vec![], trace, |trace| {
            if unknown { trace.inputs_not_known.push(note.into()); }
            Ok(())
        });
        if faults != expected_faults { failed.push(format!("{expected}, {output}, {unseen:?}: faults {faults:?}, expected {expected_faults:?}")); }
        if unseen == Some("python (TraceForbidden)") && !protected.is_empty() {
            failed.push(format!("{unseen:?}: protected {protected:?}"));
        }
        if named != notes { failed.push(format!("{expected}, {output}, {unseen:?}: notes {named:?}")); }
        let run = match result {
            Err(refused) if expected == "bounded" && matches!(refused.error, RunError::Bounded { .. }) => continue,
            Ok(run) if expected == "bounded" => {
                failed.push(format!("bounded: expected refusal, got {}", run.outcome));
                continue;
            }
            Ok(run) => run,
            Err(refused) => {
                failed.push(format!("{output}, {unseen:?}: refused {:?}", refused.error));
                continue;
            }
        };
        if run.outcome != expected { failed.push(format!("{output}, {unseen:?}: outcome {}", run.outcome)); }
        for (kind, file) in [
            (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, ""), (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
        ] {
            let row = Row::new(kind, file, "fixed");
            if run.group.iter().any(|(_, _, rows)| rows.contains(&row)) != (unknown || unseen.is_some()) || run.rows.contains(&row) {
                failed.push(format!("{output}, {unseen:?}: misplaced {row:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_preserves_worktree_reads_for_refused_and_untracked_runs() {
    for (reason, code, output, untracked, unknown, expected) in [
        ("untracked input", Some(0), "1 passed in 0.01s", vec!["other".into()], false, "pass"),
        ("unknown and untracked", Some(1), "1 failed in 0.01s", vec!["other".into()], true, "fail"),
        ("missing test", Some(4), "ERROR: not found: test.py::test", vec![], false, "gone"),
        ("unknown and missing", Some(4), "ERROR: not found: test.py::test", vec![], true, "gone"),
        ("deselected test", Some(5), "1 deselected in 0.00s", vec![], false, "gone"),
        ("told to stop", None, "", vec![], false, "told"),
    ] {
        let (result, named, faults, _) = classify_run(1, code, output, untracked, Traced::default(), |trace| {
            if unknown { trace.inputs_not_known.push("/repo/prog (inputs not known): p:test".into()); }
            Ok(())
        });
        assert!(faults.is_empty(), "{reason}: {faults:?}");
        if matches!(expected, "pass" | "fail") {
            let run = result.map_err(|r| r.error).unwrap();
            assert_eq!(run.outcome, expected, "{reason}");
            assert_eq!(run.untracked, ["other"], "{reason}");
            assert_eq!(named.len(), usize::from(unknown), "{reason}");
            continue;
        }
        assert!(named.is_empty(), "{reason}: {named:?}");
        let refused = result.unwrap_err();
        assert!(match (expected, &refused.error) {
            ("gone", RunError::Gone { .. }) => true,
            ("told", RunError::Bounded { message, .. }) => cjin_runner::ended_by_stop(message),
            _ => false,
        }, "{reason}: {:?}", refused.error);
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
        ("edited fail", 1, "1 failed in 0.01s"),
        ("unseen pass", 0, "1 passed in 0.01s"),
        ("unseen fail", 1, "1 failed in 0.01s"),
        ("unseen error", 1, "1 error in 0.01s"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let trace = Traced {
                unseen: if label.starts_with("unseen") { vec![unseen.into()] } else { vec![] },
                ..Default::default()
            };
            let (result, named, faults, _) = classify_run(1, Some(code), output, vec![], trace, |inputs| {
                if label.starts_with("edited") { *inputs.changed = Some("src/x.py".into()); }
                Ok(())
            });
            assert!(named.is_empty(), "{label}: {named:?}");
            if label.starts_with("edited") {
                let refused = result.as_ref().unwrap_err();
                assert!(matches!(&refused.error, RunError::Pending {
                    tree_changed: true, tracer_fault: false, retry_on_change: None, message, ..
                } if message == &cjin_rows::changed_while("src/x.py", "p:test")), "{label}: {:?}", refused.error);
                assert_eq!(refused.output, output, "{label}");
                assert_eq!(refused.changed, ["src/x.py"], "{label}");
                return;
            }
            let run = result.as_ref().map_err(|refused| &refused.error).unwrap();
            if let Some(expected) = label.strip_prefix("unseen ") {
                assert_eq!(run.outcome, expected, "{label}");
                for (kind, file) in [
                    (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, ""), (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
                ] {
                    let row = Row::new(kind, file, "fixed");
                    assert!(!run.group.iter().any(|(_, _, rows)| rows.contains(&row)), "{label}: {row:?}");
                }
                assert!(matches!(faults.as_slice(), [fault] if fault.contains(unseen)),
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

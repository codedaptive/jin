// codechi:test zut
use super::{execute, Command, Execution, RunError, TestCase};
use crate::legacy_watcher::LegacyWatcher;
use cjin_cases::TestKind;
use cjin_rows::{ReadRows, Row, RowSource, ABSENT, LIST, OUT, WT};
use cjin_runner::{Ending, StopKind, Unkept};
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
    files: BTreeMap<String, String>,
    stats: BTreeMap<String, String>,
    outputs: BTreeSet<String>,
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
            WT => self.files.get(name).map_or("fixed", String::as_str),
            cjin_rows::STAT => self.stats.get(name).map_or("fixed", String::as_str),
            _ => "fixed",
        };
        Row::new(kind, name, hash)
    }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows {
            rows: self.reads.clone(),
            untracked: self.untracked.clone(),
            outputs: self.outputs.clone(),
        }
    }
    fn changed_since(&self, rows: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> {
        rows.iter().find(|row| self.changed.contains(&row.name)).map(|row| row.name.clone())
    }
}

#[test]
fn execute_refuses_no_temp_folder_before_classification() {
    let met = std::time::Instant::now();
    let tracer = Fake::new([Traced {
        code: None,
        no_temp_folder: Some(cjin_tracer::NoTempFolder {
            folder: "/tmp/x".into(), kind: std::io::ErrorKind::NotADirectory,
            message: "Not a directory (os error 20)".into(), met,
        }),
        ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source::default(),
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
        args: vec![], cwd: "/repo".into(), env: vec![], rows: vec![], graph: None,
        grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
    };
    let refused = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| panic!("classify"),
        &|_| panic!("protected"), &|_| panic!("inputs_not_known"), &|_| panic!("faulted")).unwrap_err();
    let line = "4:Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)\n\
        tool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write";
    assert_eq!(refused.error.ending, Ending::Fatal(line.into()));
    assert_eq!(refused.error.faults, vec![cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"),
        cause: "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)".into(), met,
    }]);
    assert!(!refused.error.started);
    assert!(refused.error.kept.is_empty());
    assert!(refused.inputs.is_empty());
    assert_eq!(refused.error.fatal_line().as_deref(), Some(line));
}

#[test]
fn execute_carries_start_faults_met_at_or_after_the_bound() {
    cjin_runner::bound_invocation(std::time::Instant::now() + Duration::from_secs(3600));
    let deadline = cjin_runner::deadline().unwrap();
    let mut failed = Vec::new();
    for (label, met, told, code, expected_stop) in [
        ("after", deadline + Duration::from_secs(1), false, None, Some(StopKind::Bound)),
        ("tie", deadline, false, None, Some(StopKind::Bound)),
        ("before", deadline - Duration::from_secs(1), false, None, None),
        ("told before bound, late fault", deadline + Duration::from_secs(1), true, None, Some(StopKind::Ended)),
        ("exited, late fault", deadline + Duration::from_secs(1), false, Some(0), None),
    ] {
        let result = std::thread::spawn(move || {
            let tracer = Fake::new([Traced {
                code, told, why: "x could not start: permission denied".into(),
                fault: Some(cjin_tracer::StartFault {
                    reason: "tool-failed".into(), cause: "permission denied".into(), met,
                }),
                ..Default::default()
            }]);
            let ctx = Execution {
                config: &Default::default(), tracked: &BTreeSet::new(),
                evaluator: &Source { top: "/repo".into(), ..Default::default() },
                state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase {
                id: "c:test".into(), runner: "c".into(),
                kind: TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
            };
            let command = Command {
                program: "x".into(), tool_run: false, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
            };
            let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {});
            assert!(code.is_none() || result.is_ok(), "{label}: {:?}", result.as_ref().err().map(|refused| &refused.error));
            match result {
                Err(refused) => match refused.error {
                    RunError { ending: Ending::NeverStarted { message, stop }, faults, .. } if !faults.is_empty() => {
                        let fault = &faults[0];
                        assert_eq!(Some(stop), expected_stop, "{label}");
                        assert_eq!(message, cjin_runner::stop_text(stop, "c:test"), "{label}");
                        assert_eq!(fault.met, met, "{label}");
                        assert_eq!(fault.fault.reason, "tool-failed", "{label}");
                    }
                    _ => assert!(expected_stop.is_none(), "{label}: expected a start fault"),
                },
                Ok(_) => assert!(expected_stop.is_none(), "{label}: expected a refusal"),
            }
        }).join();
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_carries_failed_wait_faults_around_the_bound() {
    cjin_runner::bound_invocation(std::time::Instant::now() + Duration::from_secs(3600));
    let deadline = cjin_runner::deadline().unwrap();
    let remaining = deadline.saturating_duration_since(std::time::Instant::now());
    let many = usize::try_from(remaining.as_nanos() / cjin_runner::test_deadline().as_nanos()).unwrap() + 2;
    assert!(cjin_runner::test_limit(many).1);
    let mut failed = Vec::new();
    for (label, count, met, code) in [
        ("before", 1, std::time::Instant::now(), None),
        ("past own limit", 1, deadline + Duration::from_secs(1), None),
        ("two cases past own limit", 2, deadline + Duration::from_secs(1), None),
        ("past bound, many cases", many, deadline + Duration::from_secs(1), None),
        ("exited", 1, std::time::Instant::now(), Some(0)),
    ] {
        let result = std::thread::spawn(move || {
            let tracer = Fake::new([Traced {
                code, why: "x could not finish: wait failed".into(),
                unfinished: Some(cjin_tracer::Unfinished { cause: "wait failed".into(), met }),
                ..Default::default()
            }]);
            let ctx = Execution {
                config: &Default::default(), tracked: &BTreeSet::new(),
                evaluator: &Source { top: "/repo".into(), ..Default::default() },
                state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase {
                id: "c:test".into(), runner: "c".into(),
                kind: TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
            };
            let ids = (0..count).map(|index| if index == 0 { case.id.clone() } else { format!("c:other{index}") }).collect();
            let command = Command {
                program: "x".into(), tool_run: false, cases: count, ids, file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
            };
            let mut stop = None;
            let run = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |trace| {
                stop = trace.stop;
                Ok(())
            }, &|_| {}, &|_| {}, &|_| {}).map_err(|refused| refused.error).unwrap();
            match label {
                "before" => {
                    assert_eq!(run.outcome, "error");
                    let fault = run.fault.unwrap();
                    assert_eq!(fault.fault.reason, "internal");
                    assert_eq!(fault.fault.slower_path, "the tests run by their own tool, without Jin");
                    assert_eq!(fault.cause, "x: x: wait failed");
                    assert_eq!(fault.met, met);
                }
                "past own limit" | "two cases past own limit" => {
                    assert_eq!(run.outcome, "error");
                    assert_eq!(run.reason, Some(cjin_rows::Reason::Limit));
                    assert!(run.fault.is_none());
                    if count == 2 {
                        assert_eq!(tracer.calls.lock().unwrap()[0].limit, Duration::from_secs(60));
                        assert_eq!(stop, None);
                    }
                }
                "past bound, many cases" => {
                    assert_eq!(stop, Some(crate::Stop::Cut(StopKind::Bound)));
                    assert!(run.fault.is_none());
                }
                "exited" => assert!(run.fault.is_none()),
                _ => panic!("unexpected row"),
            }
        }).join();
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_counts_only_traces_whose_process_started() {
    use cjin_runner::{Allowance, Permit, Unbounded};
    for (label, reason, refused, code, count, expected) in [
        ("could not start", Some("tool-failed"), false, None, 0,
            "tool fault: tool-failed; slower path: suite -q run by hand until it answers, then the same command"),
        ("not installed", Some("tool-missing"), false, None, 0,
            "tool fault: tool-missing; slower path: suite installed, then the same command"),
        ("not launched", None, true, None, 0, "refused"),
        ("started", None, false, Some(0), 1, "ok"),
        ("start fault, exited", Some("tool-failed"), false, Some(0), 1, "ok"),
    ] {
        let tracer = Fake::new([Traced {
            fault: reason.map(|reason| cjin_tracer::StartFault {
                reason: reason.into(), cause: label.into(), met: std::time::Instant::now(),
            }),
            told: refused, refused,
            code, output: "1 passed in 0.01s".into(), ..Default::default()
        }]);
        let permit = Allowance::new(&Unbounded, &cjin_runner::ChecksPassed);
        let ctx = Execution {
            config: &Default::default(), tracked: &BTreeSet::new(),
            evaluator: &Source { top: "/repo".into(), ..Default::default() },
            state: Path::new("/state"), tracer: &tracer, tools: None, events: None, permit: &permit,
        };
        let case = TestCase { id: "r:test".into(), runner: "r".into(),
            kind: TestKind::Pytest { node: "test.py::test".into() } };
        let command = Command {
            program: "suite".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
            rewrites: None, args: vec!["-q".into()], cwd: "/repo".into(), env: vec![],
            rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(),
        };
        assert!(permit.start(&[&case]).is_ok());
        let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {});
        let actual = match &result {
            Ok(_) => "ok".to_string(),
            Err(refused) => match &refused.error {
                error @ RunError { ending: Ending::Fatal(_), started: false, .. } =>
                    error.fatal_line().unwrap_or_default().lines().next_back().unwrap_or_default().to_string(),
                RunError { ending: Ending::NeverStarted { stop: StopKind::Refused, .. }, faults, .. } if faults.is_empty() =>
                    "refused".to_string(),
                other => format!("{other:?}"),
            },
        };
        assert_eq!(actual, expected, "{label}");
        assert_eq!(tracer.calls.lock().unwrap().len(), 1, "{label}");
        assert_eq!(permit.count(), count, "{label}");
    }
}

#[test]
fn execute_told_file_run_is_not_a_startup_fault() {
    let tracer = Fake::new([Traced {
        told: true, code: None, unseen: vec!["suite (TracerCannotStart)".into()], ..Default::default()
    }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { top: "/repo".into(), ..Default::default() },
        state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: "c:test".into(), runner: "c".into(),
        kind: TestKind::Cargo { root: ".".into(), kind: "test".into(), target: "suite".into(), name: "test".into() },
    };
    let command = Command {
        program: "suite".into(), tool_run: false, cases: 2, ids: vec![case.id.clone(), "c:other".into()], file: case.file(),
        args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, grace: Duration::ZERO,
        untracked: Vec::new(), rewrites: None,
    };
    let mut stop = None;
    let mut ended = None;
    let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |trace| {
        stop = trace.stop;
        ended = trace.ended;
        Ok(())
    }, &|_| {}, &|_| {}, &|_| {});
    assert_eq!(stop, Some(crate::Stop::Cut(StopKind::Ended)));
    assert_eq!(ended, Some(StopKind::Ended));
    if let Err(refused) = result {
        assert!(matches!(refused.error, RunError { ending: Ending::Bounded { stop: StopKind::Ended, .. }, .. }));
    }
}

#[test]
#[cfg(target_os = "macos")]
fn execute_marks_a_test_run_so_the_system_tools_it_starts_run_as_themselves() {
    let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { top: "/repo".into(), ..Default::default() },
        state: Path::new("/state"), tracer: &tracer, tools: Some(Path::new("/tools")), events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "r:test".into(), runner: "r".into(), kind: TestKind::Pytest { node: "test.py::test".into() } };
    let command = Command {
        program: "suite".into(), tool_run: false, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
        rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
    };
    execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}).map_err(|r| r.error).unwrap();
    let marker: Vec<_> = tracer.calls.lock().unwrap()[0].env.iter()
        .filter(|(name, _)| name == "JIN_SYSTEM_TOOLS").map(|(_, value)| value.clone()).collect();
    assert_eq!(marker, ["cc:c++:clang:clang++:ld:ld64:xcrun:ar:*"]);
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
                state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase { id: "r:test".into(), runner: "r".into(), kind };
            let command = Command {
                program: "suite".into(), tool_run: false, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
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
    const LIB: &str = "/elsewhere/lib.dylib";
    let mut mismatches = Vec::new();
    const LOCK: &str = "Cargo.lock";
    const DECLARED_LOCK: &str = "decl/Cargo.lock";
    const MARK_ERROR: &str = "cannot write or remove a mark in /tmp/jin-mark-run: permission denied";
    for (label, reads, changed, unseen, tracked, must_refuse) in [
        ("late reports", vec![Row::new(OUT, MODEL, "fixed")], None, vec![], vec![], true),
        ("mark error", vec![Row::new(OUT, MODEL, "fixed")], None, vec![], vec![], true),
        ("late and edited", vec![Row::new(OUT, MODEL, "fixed")], Some(MODEL), vec![], vec![], true),
        ("edited", vec![Row::new(OUT, MODEL, "fixed")], Some(MODEL), vec![], vec![], true),
        ("created", vec![Row::new(OUT, MODEL, ABSENT)], Some(MODEL), vec![], vec![], true),
        ("unchanged", vec![Row::new(OUT, MODEL, "fixed")], None, vec![], vec![], false),
        ("undeclared read", vec![Row::new(OUT, LIB, "fixed")], Some(LIB), vec![], vec![], false),
        ("compiler", vec![], Some("/usr/bin/cc"), vec!["/usr/bin/cc (Protected)".into()], vec![], false),
        ("utility", vec![], Some("/usr/bin/true"), vec!["/usr/bin/true (Protected)".into()], vec![], false),
        ("tracked lock gone", vec![Row::new(WT, LOCK, "older")], Some(LOCK), vec![], vec![LOCK], false),
        ("untracked lock gone", vec![Row::new(WT, LOCK, "older")], Some(LOCK), vec![], vec![], true),
        ("declared tracked lock gone", vec![Row::new(WT, DECLARED_LOCK, "older")], Some(DECLARED_LOCK), vec![],
            vec![DECLARED_LOCK], true),
    ] {
        let source = Source {
            top: "/repo".into(), declared: vec!["/outside".into(), "/repo/decl/Cargo.lock".into()], reads,
            changed: changed.into_iter().map(str::to_owned).collect(), ..Default::default()
        };
        let tracer = Fake::new([Traced {
            code: Some(0), output: "1 passed in 0.01s".into(), unseen, ..Default::default()
        }]);
        let tracked: BTreeSet<String> = tracked.into_iter().map(str::to_owned).collect();
        let events = |_| cjin_rows::WatchedChanges {
            late: matches!(label, "late reports" | "late and edited"),
            mark_error: (label == "mark error").then(|| MARK_ERROR.into()),
            ..Default::default()
        };
        let watcher = LegacyWatcher(&events);
        let ctx = Execution {
            config: &Default::default(), tracked: &tracked, evaluator: &source,
            state: Path::new("/state"), tracer: &tracer, tools: None,
            events: if matches!(label, "late reports" | "mark error" | "late and edited") { Some(&watcher) } else { None },
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let case = TestCase {
            id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
        };
        let command = Command {
            program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
            rows: vec![], graph: None, grace: Duration::ZERO,
            untracked: Vec::new(), rewrites: None,
        };
        let before = std::time::Instant::now();
        match execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}) {
            Err(refused) if label == "late reports" => {
                assert!(matches!(&refused.error.ending, Ending::Pending {
                    unkept: Some(Unkept::LateReports), message, fault: None, tracer_fault: false, ..
                } if message.contains("during p:test came late") && message.ends_with("left to run: p:test.")), "{:?}", refused.error);
            }
            Err(refused) if label == "mark error" => {
                let pending = matches!(&refused.error.ending, Ending::Pending { tracer_fault: false, .. });
                let fault = matches!(refused.error.faults.as_slice(), [met] if met.fault.reason == cjin_cases::NO_TEMP_FOLDER
                    && met.cause == MARK_ERROR && met.met >= before && met.met <= std::time::Instant::now());
                if !(pending && fault) { mismatches.push(format!("{label}: {:?}", refused.error)); }
            }
            Err(refused) if must_refuse && matches!(&refused.error.ending, Ending::Pending {
                unkept: Some(Unkept::Changed(file)), retry_on_change: None, ..
            } if Some(file.as_str()) == changed) => {}
            Ok(_) if !must_refuse => {}
            Err(refused) => mismatches.push(format!("{label}: {:?}", refused.error)),
            Ok(_) => mismatches.push(format!("{label}: expected refusal")),
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

fn execute_rewrite(
    evaluator: &(dyn RowSource + Sync), started: SystemTime, trace: Traced,
    events: impl Fn(SystemTime) -> cjin_rows::WatchedChanges + Sync, rows: Vec<Row>, rewrites: crate::Rewrites,
) -> Result<super::TestRun, Box<super::Refused>> {
    let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..trace }]);
    let watcher = LegacyWatcher(&events);
    let ctx = Execution {
        config: &Default::default(), tracked: &BTreeSet::new(), evaluator,
        state: evaluator.top(), tracer: &tracer, tools: None, events: Some(&watcher),
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
        args: vec![], cwd: evaluator.top().into(), env: vec![], rows, graph: None, grace: Duration::ZERO,
        untracked: Vec::new(), rewrites: Some(rewrites),
    };
    execute(&ctx, &case, started, command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {})
}

#[test]
fn execute_accepts_only_unchanged_build_rewrites() {
    const NAME: &str = "target/debug/build/x/build-script-build";
    let top = Path::new(if cfg!(windows) { "C:\\repo" } else { "/repo" });
    let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let started = at(10);
    let record = crate::Written { changed: at(12), identity: (1, 7), size: 5, mode: 0o644 };
    let mut failed = Vec::new();
    for (label, event, writer, hash, made, taken, current, accepted) in [
        ("build's own write", false, "none", "fixed", true, 5, Some(record), true),
        ("event", true, "none", "fixed", true, 5, Some(record), true),
        ("mode changed from before the run", false, "none", "fixed", true, 5, Some(record), false),
        ("no before-run mode", false, "none", "fixed", true, 5, Some(record), false),
        ("write after the record", false, "none", "fixed", true, 5, Some(crate::Written { changed: at(14), ..record }), false),
        ("identity changed", false, "none", "fixed", true, 5, Some(crate::Written { identity: (1, 8), ..record }), false),
        ("size changed", false, "none", "fixed", true, 5, Some(crate::Written { size: 6, ..record }), false),
        ("mode changed", false, "none", "fixed", true, 5, Some(crate::Written { mode: 0o600, ..record }), false),
        ("other writer", false, "process", "fixed", true, 5, Some(record), false),
        ("other flat writer", false, "flat", "fixed", true, 5, Some(record), false),
        ("unrelated unresolved writer", false, "unreadable", "fixed", true, 5, Some(record), true),
        ("different bytes", false, "none", "other", true, 5, Some(record), false),
        ("not made by build", false, "none", "fixed", false, 5, Some(record), false),
        ("record not before start", false, "none", "fixed", true, 10, Some(record), false),
        ("file gone now", false, "none", "fixed", true, 5, None, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let path = top.join(NAME);
            let source = Source {
                top: top.into(), reads: vec![Row::new(WT, NAME, "fixed")],
                changed: if writer == "unreadable" { BTreeSet::new() } else { [NAME.to_owned()].into() },
                ..Default::default()
            };
            let processes = if writer == "process" {
                [(1, cjin_tracer::Process { writes: [path.clone()].into(), ..Default::default() })].into()
            } else { BTreeMap::new() };
            let writes = match writer {
                "flat" => [path.clone()].into(),
                "unreadable" => [top.join("bad\0name")].into(),
                _ => BTreeSet::new(),
            };
            let events = |_| cjin_rows::WatchedChanges {
                written: if event { [NAME.to_owned()].into() } else { BTreeSet::new() }, ..Default::default()
            };
            let rewrites = crate::Rewrites {
                before: cjin_rows::BeforeRun::new(&[Row::new(WT, NAME, hash)], at(taken)),
                modes: match label {
                    "mode changed from before the run" => [(NAME.to_owned(), 0o600)].into(),
                    "no before-run mode" => BTreeMap::new(),
                    _ => [(NAME.to_owned(), record.mode)].into(),
                },
                made: if made { [(path, record)].into() } else { BTreeMap::new() },
                locks: BTreeMap::new(),
                stamp: Box::new(move |_| current),
            };
            let trace = Traced { processes, writes, ..Default::default() };
            match execute_rewrite(&source, started, trace, events, vec![], rewrites) {
                Ok(_) if accepted => {}
                Err(refused) if !accepted => match refused.error {
                    RunError { ending: Ending::Pending { message, .. }, .. } => assert!(message.contains(NAME), "{label}: {message}"),
                    error => panic!("{label}: {error:?}"),
                },
                Ok(_) => panic!("{label}: expected refusal"),
                Err(refused) => panic!("{label}: {:?}", refused.error),
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
#[test]
fn execute_keeps_a_stable_unreadable_input_during_build_rewrites() {
    const NAME: &str = "input";
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join(NAME);
    let source = cjin_evaluator::Evaluator::new(root.path());
    let started = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
    let run = |row| {
        let record = crate::Written { changed: started, identity: (1, 7), size: 5, mode: 0o644 };
        let rewrites = crate::Rewrites {
            before: cjin_rows::BeforeRun::new(&[], SystemTime::UNIX_EPOCH), modes: BTreeMap::new(),
            made: [(root.path().join("target/build-script-build"), record)].into(), locks: BTreeMap::new(),
            stamp: Box::new(move |_| Some(record)),
        };
        execute_rewrite(&source, started, Traced::default(), |_| Default::default(), vec![row], rewrites)
            .map_err(|refused| refused.error.ending)
    };
    std::fs::write(&input, b"data").unwrap();
    let readable = source.now(WT, NAME);
    std::fs::remove_file(&input).unwrap();
    std::os::unix::fs::symlink(NAME, &input).unwrap();
    source.forget();
    let unreadable = source.now(WT, NAME);
    let lost = run(readable);
    let stable = run(unreadable.clone());
    std::fs::remove_file(&input).unwrap();
    std::fs::write(&input, b"data").unwrap();
    for (label, result) in [("became unreadable", lost), ("became readable", run(unreadable))] {
        assert!(matches!(&result, Err(Ending::Pending { unkept: Some(Unkept::Changed(path)), .. }) if path == NAME), "{label}: {result:?}");
    }
    assert!(stable.unwrap().rows.contains(&Row::new(WT, NAME, cjin_rows::UNREADABLE)));
}

#[test]
fn execute_dates_an_own_lock_by_its_record() {
    const LOCK: &str = "Cargo.lock";
    let top = Path::new(if cfg!(windows) { "C:\\repo" } else { "/repo" });
    let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let mut failed = Vec::new();
    for (label, kind, name, hash, mode, changed, ended, accepted) in [
        ("same bytes and mode", WT, LOCK, "lockbytes", 0o644, 4, 5, true),
        ("same bytes, written again after the call", WT, LOCK, "lockbytes", 0o644, 14, 5, false),
        ("other bytes", WT, LOCK, "otherbytes", 0o644, 4, 5, false),
        ("other mode", WT, LOCK, "lockbytes", 0o600, 4, 5, false),
        ("call ended after the start", WT, LOCK, "lockbytes", 0o644, 4, 12, true),
        ("listing, lock other bytes", LIST, ".", "otherbytes", 0o644, 4, 5, true),
        ("listing, lock same bytes and mode", LIST, ".", "lockbytes", 0o644, 4, 5, true),
        ("listing, lock named, call ended after the start", LIST, ".", "lockbytes", 0o644, 4, 12, true),
        ("listing, same bytes, own call ended after the start", LIST, ".", "lockbytes", 0o644, 11, 12, true),
        ("listing, another writer renamed the lock in with the same bytes", LIST, ".", "lockbytes", 0o644, 14, 5, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let source = Source {
                top: top.into(), reads: vec![Row::new(kind, name, hash)], files: [(LOCK.to_owned(), hash.to_owned())].into(),
                changed: [LOCK.to_owned()].into(), ..Default::default()
            };
            let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
            let events = |_| cjin_rows::WatchedChanges {
                written: [LOCK.to_owned()].into(), named: [LOCK.to_owned()].into(), lost: false, late: false, mark_error: None,
            };
            let watcher = LegacyWatcher(&events);
            let ctx = Execution {
                config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
                state: top, tracer: &tracer, tools: None, events: Some(&watcher),
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase {
                id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
            };
            let current = crate::Written { changed: at(changed), identity: (1, 7), size: 9, mode };
            let command = Command {
                program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: top.into(), env: vec![], rows: vec![],
                graph: None, grace: Duration::ZERO, untracked: Vec::new(),
                rewrites: Some(crate::Rewrites {
                    before: cjin_rows::BeforeRun::new(&[], at(5)), modes: BTreeMap::new(), made: BTreeMap::new(),
                    locks: [(LOCK.to_owned(), crate::OwnWrite { hash: "lockbytes".into(), mode: 0o644, ended: at(ended) })].into(),
                    stamp: Box::new(move |_| Some(current)),
                }),
            };
            match execute(&ctx, &case, at(10), command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}) {
                Ok(_) => assert!(accepted, "{label}: expected refusal"),
                Err(refused) => match refused.error {
                    RunError { ending: Ending::Pending { message, .. }, .. } => {
                        assert!(!accepted && message.starts_with(&format!("{name} changed while ")), "{label}: {message}");
                    }
                    error => panic!("{label}: {error:?}"),
                },
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_holds_the_top_listing_only_for_a_name_the_run_did_not_make() {
    const NAME: &str = "out.txt";
    let path = PathBuf::from("/repo").join(NAME);
    let mut failed = Vec::new();
    for (label, outputs, trace, names_changed, lost, expected) in [
        ("made by a traced run", vec![NAME],
            Traced { created: [path.clone()].into(), writes: [path.clone()].into(), ..Default::default() }, true, false, None),
        ("there at the start, written again", vec![],
            Traced { writes: [path.clone()].into(), ..Default::default() }, false, false, None),
        ("made by an untraced run", vec![],
            Traced { unseen: vec!["python (TracerCannotStart)".into()], ..Default::default() }, true, false, Some(".")),
        ("lost event", vec![], Traced::default(), false, true, Some("the worktree (a file event was lost)")),
    ] {
        let result = std::panic::catch_unwind(|| {
            let source = Source {
                top: "/repo".into(), outputs: outputs.into_iter().map(str::to_owned).collect(),
                stats: [(".".to_owned(), cjin_rows::DIRECTORY.to_owned())].into(),
                changed: if names_changed { [".".to_owned()].into() } else { BTreeSet::new() },
                ..Default::default()
            };
            let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..trace }]);
            let events = |_| cjin_rows::WatchedChanges {
                written: [NAME.to_owned()].into(),
                named: if label == "made by a traced run" { [NAME.to_owned()].into() } else { BTreeSet::new() },
                lost, late: false, mark_error: None,
            };
            let watcher = LegacyWatcher(&events);
            let ctx = Execution {
                config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &source,
                state: Path::new("/state"), tracer: &tracer, tools: None, events: Some(&watcher),
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase {
                id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
            };
            let command = Command {
                program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(),
                args: vec![], cwd: "/repo".into(), env: vec![], rows: vec![], graph: None,
                grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
            };
            let classify = |inputs: crate::TraceInputs<'_>| {
                inputs.inputs_not_known.push("/repo/prog (inputs not known): p:test".into());
                Ok(())
            };
            match execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {}, &|_| {}, &|_| {}) {
                Ok(run) => assert!(expected.is_none() && run.outcome == "pass", "{label}: kept {}", run.outcome),
                Err(refused) => match refused.error {
                    RunError { ending: Ending::Pending { unkept: Some(Unkept::Changed(file)), message, .. }, .. } => {
                        assert_eq!(Some(file.as_str()), expected, "{label}");
                        assert!(message.starts_with(&format!("{file} changed while p:test ran")), "{label}: {message}");
                    }
                    error => panic!("{label}: {error:?}"),
                },
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn classify_run(
    cases: usize, code: Option<i32>, output: &str, untracked: Vec<String>, trace: Traced,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>, Vec<String>) {
    classify_run_with(&["p:test", "p:other"][..cases], &[], code, output, untracked, trace, classify)
}

fn classify_run_with(
    ids: &[&str], per_case: &[&str], code: Option<i32>, output: &str, untracked: Vec<String>, trace: Traced,
    classify: impl FnOnce(crate::TraceInputs<'_>) -> Result<(), String>,
) -> (Result<super::TestRun, Box<super::Refused>>, Vec<String>, Vec<String>) {
    let mut config = cjin_cases::JinConfig::default();
    config.feedback.per_case = per_case.iter().map(|name| (*name).into()).collect();
    let mut traced = Traced { code, told: code.is_none(), output: output.into(), ..trace };
    if traced.reads.is_empty() {
        traced.reads = ["/repo/bin/codeteam-land".into()].into();
    }
    let tracer = Fake::new([traced]);
    let ctx = Execution {
        config: &config, tracked: &["src/a.rs".into(), "docs/b.md".into()].into(), evaluator: &Source {
            top: "/repo".into(), untracked, reads: vec![Row::new(WT, "bin/codeteam-land", "absent")],
            ..Default::default()
        },
        state: Path::new("/state"), tracer: &tracer, tools: Some(Path::new("/state/tools")), events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: ids[0].into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
    };
    let command = Command {
        program: "python".into(), tool_run: true, cases: ids.len(), file: "test.py".into(), args: vec![], cwd: "/repo".into(), env: vec![],
        ids: ids.iter().map(|id| (*id).into()).collect(),
        rows: vec![], graph: None, grace: Duration::ZERO,
        untracked: Vec::new(), rewrites: None,
    };
    let notes = std::cell::RefCell::new(Vec::new());
    let faults = std::cell::RefCell::new(Vec::new());
    let result = execute(
        &ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {},
        &|note| notes.borrow_mut().push(note.to_owned()),
        &|fault| faults.borrow_mut().push(fault.to_owned()),
    );
    (result, notes.into_inner(), faults.into_inner())
}

#[test]
fn execute_stamps_the_end_before_classifying_and_carries_the_traced_evidence() {
    let entered = std::cell::Cell::new(SystemTime::UNIX_EPOCH);
    let trace = Traced {
        created: [PathBuf::from("/scratch/made")].into(), removed: [PathBuf::from("/scratch/gone")].into(),
        ..Default::default()
    };
    let before = SystemTime::now();
    let (result, _, _) = classify_run(1, Some(0), "1 passed in 0.01s", vec![], trace, |_| {
        entered.set(SystemTime::now());
        Ok(())
    });
    let run = result.map_err(|r| r.error).unwrap();
    assert!(before <= run.ended_at && run.ended_at <= entered.get());
    assert_eq!(run.started, SystemTime::UNIX_EPOCH);
    assert_eq!(run.evidence, cjin_rows::RunEvidence {
        created: [PathBuf::from("/scratch/made")].into(), removed: [PathBuf::from("/scratch/gone")].into(),
        ..Default::default()
    });
}

#[test]
fn execute_keeps_the_measured_process_time_before_splitting() {
    for (cases, wall, expected) in [(1, Duration::ZERO, 0), (2, Duration::from_micros(12_345), 12)] {
        let trace = Traced { wall, ..Default::default() };
        let (result, _, _) = classify_run(cases, Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
        let run = result.map_err(|r| r.error).unwrap();
        assert_eq!((run.duration_ms, run.file_duration_ms), (Some(expected), None), "{cases}");
    }
}

#[test]
fn a_held_batch_keeps_the_stop_kind_and_reports_untraced_reads() {
    let (result, _, faults) = classify_run(2, None, "", vec![], Traced::default(), |trace| {
        *trace.refusal = Some("refused".into());
        Err("lost trace".into())
    });
    let refused = result.unwrap_err();
    assert!(matches!(refused.error, RunError { ending: Ending::Bounded { stop: StopKind::Ended, .. }, ref kept, .. } if kept == &[None, None]));
    assert_eq!(faults.len(), 1);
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
        let (result, named, faults) = classify_run(cases, Some(code), output, vec![], Traced::default(), |trace| {
            if unknown { trace.inputs_not_known.push(note.into()); }
            Ok(())
        });
        let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|r| &r.error);
        assert_eq!(actual, Ok(expected), "{cases}: {output}");
        assert!(faults.is_empty(), "{cases}: {faults:?}");
        assert_eq!(named, notes, "{cases}: {output}");
        let run = result.map_err(|r| r.error).unwrap();
        for (kind, file) in [
            (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, "."), (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
        ] {
            let row = Row::new(kind, file, "fixed");
            assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), unknown, "{file}: {output}");
            assert!(!run.rows.contains(&row));
        }
    }
}

#[test]
fn interpreter_starts_cover_every_tracked_file() {
    let mut failed = Vec::new();
    let framework = "/opt/homebrew/Cellar/python@3.15/3.15.3/Frameworks/Python.framework/Versions/3.15/Resources/Python.app/Contents/MacOS/Python";
    let lost = "/usr/bin/python3 (ReadLost)";
    let startup = "/usr/bin/python (TracerCannotStart)";
    let node = "/usr/local/bin/node (NotInjected)";
    let same = "/usr/bin/python (NotInjected)";
    let windows = "C:/Python/python.exe (NotInjected)";
    let other = "/opt/x/python (NotInjected)";
    let child_startup = "/usr/bin/python3 (TracerCannotStart: No such file or directory (os error 2))";
    let copy_start = "/opt/homebrew/bin/python3.15 (TracerCannotStart: cannot start traced copy: Operation not permitted (os error 1))";
    let copy_prepare = "/opt/homebrew/bin/python3 (TracerCannotStart: cannot prepare traced copy: No space left on device (os error 28))";
    let copy_load = "/opt/My Tools (v2)/python3 (TracerCannotStart: the signed copy did not load the tracer)";
    let rows: [(&str, bool, Option<&str>, &[&str], Option<&str>, Option<&str>, &[&str]); 23] = [
        ("python child whose traced copy cannot start", true, None, &[copy_start], Some("/opt/homebrew/bin/python3.15"), Some(copy_start), &[]),
        ("python child whose traced copy cannot be prepared", true, None, &[copy_prepare], Some("/opt/homebrew/bin/python3"), Some(copy_prepare), &[]),
        ("python child under a path with a parenthesis", true, None, &[copy_load], Some("/opt/My Tools (v2)/python3"), Some(copy_load), &[]),
        ("protected interpreter whose traced copy cannot start", true, None, &["/bin/bash (Protected)"], Some("/bin/bash"), None, &[]),
        ("python child with a nested tracer startup error", true, None, &[child_startup], Some("/usr/bin/python3"), Some(child_startup), &[]),
        ("untraced python child under a traced root", true, None, &["/usr/bin/python3 (NotInjected)"], Some("/usr/bin/python3"), None, &["/usr/bin/python3 (NotInjected)"]),
        ("same-named child before the tool's own entry", false, None, &[same, "python (TracerCannotStart)"], Some("/usr/bin/python"), Some("python (TracerCannotStart)"), &[same]),
        ("same-named child of an untraced tool", false, None, &[same, same], Some("/usr/bin/python"), Some(same), &[]),
        ("same-named child elsewhere", false, None, &[same, other], Some("/opt/x/python"), Some(same), &[other]),
        ("untraced tool with its .exe", false, None, &[windows], None, Some(windows), &[]),
        ("versioned python", true, Some("/usr/bin/python3.12"), &[], Some("/usr/bin/python3.12"), None, &[]),
        ("framework python", true, Some(framework), &[], Some(framework), None, &[]),
        ("node", true, Some("/usr/local/bin/node"), &[], Some("/usr/local/bin/node"), None, &[]),
        ("protected shell", true, None, &["/bin/sh (Protected)"], Some("/bin/sh"), None, &[]),
        ("traced copy of a protected shell", true, Some("/state/tools/.hardened/k/sh"), &[], Some("/state/tools/.hardened/k/sh"), None, &[]),
        ("lost child reads", true, None, &[lost], Some("/usr/bin/python3"), None, &[lost]),
        ("tool root", true, None, &[], None, None, &[]),
        ("protected tool", false, None, &["/usr/bin/python (Protected)"], None, None, &[]),
        ("untraced tool", false, None, &[startup], None, Some(startup), &[]),
        ("child of an untraced tool", false, None, &[startup, node], Some("/usr/local/bin/node"), Some(startup), &[node]),
        ("copy", true, Some("/bin/cp"), &[], None, None, &[]),
        ("target build", true, Some("/repo/target/debug/bash"), &[], None, None, &[]),
        ("state build", true, Some("/state/cargo-work/x/ruby"), &[], None, None, &[]),
    ];
    for (label, rooted, child, unseen, image, fault, quiet) in rows {
        let row = std::panic::catch_unwind(|| {
            let mut trace = Traced::default();
            if rooted {
                trace.processes.insert(1, cjin_tracer::Process {
                    parent: 0, image: "/opt/homebrew/bin/python3".into(), ..Default::default()
                });
            }
            if let Some(child) = child {
                trace.processes.insert(2, cjin_tracer::Process {
                    parent: 1, image: child.into(), ..Default::default()
                });
            }
            trace.unseen.extend(unseen.iter().map(|entry| entry.to_string()));
            let (result, notes, faults) = classify_run(1, Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
            for entry in quiet {
                assert!(faults.iter().all(|msg| !msg.contains(entry)), "{label}: {faults:?}");
            }
            match fault {
                Some(entry) => assert!(matches!(faults.as_slice(), [msg] if msg.contains(entry)), "{label}: {faults:?}"),
                None => assert!(faults.is_empty(), "{label}: {faults:?}"),
            }
            let expected: Vec<_> = image.into_iter().map(|name| {
                format!("{name} (inputs not known): results cover every tracked file for p:test. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"].")
            }).collect();
            assert_eq!(notes, expected, "{label}");
            let run = result.map_err(|r| r.error).unwrap();
            assert_eq!(run.outcome, "pass", "{label}");
            for file in ["src/a.rs", "docs/b.md"] {
                let row = Row::new(WT, file, "fixed");
                assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), image.is_some(), "{label}: {file}");
            }
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn python_launcher_continuations_are_not_interpreter_starts() {
    let mut failed = Vec::new();
    for (label, processes, image) in [
        ("root launcher", vec![(1, 0, "C:/w/jin-env/Scripts/python3.EXE"), (2, 1, "C:/Program Files/Python313/python.exe")], None),
        ("child launcher", vec![(1, 0, "C:/Program Files/Python313/python.exe"), (2, 1, "C:/w/jin-env/Scripts/python3.EXE"), (3, 2, "C:/Program Files/Python313/python.exe")], Some("C:/w/jin-env/Scripts/python3.EXE")),
        ("lowercase scripts", vec![(1, 0, "C:/w/jin-env/scripts/python3.EXE"), (2, 1, "C:/Program Files/Python313/python.exe")], None),
        ("unix child", vec![(1, 0, "/w/venv/bin/python3"), (2, 1, "/w/venv/bin/python3")], Some("/w/venv/bin/python3")),
        ("same venv child", vec![(1, 0, "C:/w/jin-env/Scripts/python3.EXE"), (2, 1, "C:/w/jin-env/Scripts/python.exe")], Some("C:/w/jin-env/Scripts/python.exe")),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut trace = Traced::default();
            for (pid, parent, image) in processes {
                trace.processes.insert(pid, cjin_tracer::Process { parent, image: image.into(), ..Default::default() });
            }
            let (result, notes, faults) = classify_run(1, Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
            assert!(faults.is_empty(), "{label}: {faults:?}");
            let expected: Vec<_> = image.into_iter().map(|name| {
                format!("{name} (inputs not known): results cover every tracked file for p:test. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"].")
            }).collect();
            assert_eq!(notes, expected, "{label}");
            let run = result.map_err(|r| r.error).unwrap();
            assert_eq!(run.outcome, "pass", "{label}");
            for file in ["src/a.rs", "docs/b.md"] {
                let row = Row::new(WT, file, "fixed");
                assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), image.is_some(), "{label}: {file}");
            }
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn interpreter_note_names_every_case_in_the_shared_trace() {
    let mut failed = Vec::new();
    for (per_case, expected) in [
        (&[][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test, p:other. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."),
        (&["test.py"][..], "/usr/bin/python3 (inputs not known): results cover every tracked file for p:test, p:other"),
    ] {
        let row = std::panic::catch_unwind(|| {
            let trace = Traced {
                processes: [(1, cjin_tracer::Process { parent: 0, image: "/usr/bin/python3".into(), ..Default::default() })].into(),
                unseen: vec!["/usr/bin/python3 (Protected)".into()], ..Default::default()
            };
            let (result, notes, faults) = classify_run_with(&["p:test", "p:other"], per_case, Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
            assert_eq!(result.map_err(|r| r.error).unwrap().outcome, "pass");
            assert!(faults.is_empty(), "{faults:?}");
            assert_eq!(notes, [expected], "per_case: {per_case:?}");
        });
        if row.is_err() { failed.push(per_case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn interpreter_notes_are_limited_to_each_launch() {
    let trace = Traced {
        processes: [(1, cjin_tracer::Process { parent: 0, image: "/usr/bin/python3".into(), ..Default::default() })].into(),
        unseen: vec!["/usr/bin/python3 (Protected)".into()], ..Default::default()
    };
    let (_, first, _) = classify_run_with(&["p:test"], &[], Some(0), "1 passed in 0.01s", vec![], trace.clone(), |_| Ok(()));
    let (_, second, _) = classify_run_with(&["p:other"], &[], Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
    assert_eq!(first, ["/usr/bin/python3 (inputs not known): results cover every tracked file for p:test. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."]);
    assert_eq!(second, ["/usr/bin/python3 (inputs not known): results cover every tracked file for p:other. To widen only the test that starts it, set [feedback] per_case = [\"test.py\"]."]);
}

#[test]
fn execute_keeps_results_without_a_trace() {
    use std::cell::RefCell;
    let mut failed = Vec::new();
    for (label, untracked, unseen, ids, code, over_limit, expected, named, programs, names_results) in [
        ("startup", vec![], "test (TracerCannotStart)", &["p:test"][..], Some(1), false, Some("fail"), true, vec![], false),
        ("protected", vec![], "echo (TraceForbidden)", &["p:test"][..], Some(1), false, Some("fail"), false, vec!["echo"], false),
        ("untracked", vec!["other".into()], "test (TracerCannotStart)", &["p:test"][..], Some(1), false, Some("fail"), true, vec![], false),
        ("shared trace", vec![], "python (TracerCannotStart: could not make the scratch TMPDIR: x)", &["p:a", "p:b"][..], Some(1), false, Some("fail"), true, vec![], true),
        ("own limit", vec![], "child (ReadLost)", &["p:test"][..], None, true, None, true, vec![], false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let tracer = Fake::new([Traced {
                code, over_limit: over_limit.then(std::time::Instant::now), output: "1 failed in 0.01s".into(),
                unseen: vec![unseen.into()], ..Default::default()
            }]);
            let ctx = Execution {
                config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &Source { untracked, ..Default::default() },
                state: Path::new("/state"), tracer: &tracer, tools: None, events: None,
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase {
                id: ids[0].into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() },
            };
            let command = Command {
                program: "python".into(), tool_run: true, cases: ids.len(), ids: ids.iter().map(|id| (*id).into()).collect(), file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
            };
            let protected = RefCell::new(Vec::new());
            let faulted = RefCell::new(Vec::new());
            let result = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, |_| Ok(()),
                &|program| protected.borrow_mut().push(program.to_owned()), &|_inputs_not_known| {},
                &|fault| faulted.borrow_mut().push(fault.to_owned()));
            let actual = result.as_ref().map(|run| run.outcome.as_str()).map_err(|e| match &e.error {
                RunError { ending: Ending::Pending { .. }, .. } => "Pending",
                other => panic!("{other:?}"),
            });
            let faulted = faulted.into_inner();
            assert_eq!(faulted.len(), usize::from(named), "{label}: {faulted:?}");
            assert!(faulted.iter().all(|fault| fault.contains(unseen)), "{label}: {faulted:?}");
            if names_results {
                for id in ids {
                    assert!(faulted[0].contains(id), "{label}: {:?}", faulted[0]);
                }
                assert!(!faulted[0].contains("Its reads are unknown."), "{label}: {:?}", faulted[0]);
            }
            if let Some(expected) = expected {
                assert_eq!(actual, Ok(expected), "{label}");
            }
            assert_eq!(protected.into_inner(), programs, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_preserves_worktree_reads_for_refused_and_untracked_runs() {
    for (reason, code, output, untracked, unknown, expected) in [
        ("untracked input", Some(0), "1 passed in 0.01s", vec!["other".into()], false, "pass"),
        ("unknown and untracked", Some(1), "1 failed in 0.01s", vec!["other".into()], true, "fail"),
        ("missing file", Some(4), "ERROR: file or directory not found: test.py", vec![], false, "file"),
        ("missing test", Some(4), "ERROR: not found: test.py::test", vec![], false, "gone"),
        ("unknown and missing", Some(4), "ERROR: not found: test.py::test", vec![], true, "gone"),
        ("deselected test", Some(5), "1 deselected in 0.00s", vec![], false, "gone"),
        ("told to stop", None, "", vec![], false, "told"),
    ] {
        let (result, named, faults) = classify_run(1, code, output, untracked, Traced::default(), |trace| {
            assert_eq!(trace.output, output, "{reason}");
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
            ("file", RunError { ending: Ending::FileNotFound { file, .. }, .. }) => file == "test.py",
            ("gone", RunError { ending: Ending::Gone { .. }, .. }) => true,
            ("told", RunError { ending: Ending::Bounded { stop: StopKind::Ended, .. }, .. }) => true,
            _ => false,
        }, "{reason}: {:?}", refused.error);
        assert!(refused.inputs.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{reason}");
    }
}

#[test]
fn unknown_base_keeps_the_run_with_wide_cover() {
    let mut failed = Vec::new();
    for (unseen, wide) in [("/repo/bin/child (UnknownBase)", true), ("/repo/bin/child (ReadLost)", false)] {
        let result = std::panic::catch_unwind(|| {
            let trace = Traced { unseen: vec![unseen.into()], ..Default::default() };
            let (result, notes, faults) = classify_run(2, Some(0), "1 passed in 0.01s", vec![], trace, |_| Ok(()));
            assert!(matches!(faults.as_slice(), [fault] if fault.contains(unseen)
                && fault.contains("p:test") && fault.contains("p:other")), "{unseen}: {faults:?}");
            if wide {
                assert!(matches!(notes.as_slice(), [note] if note.contains("/repo/bin/child")
                    && note.contains("inputs not known") && note.contains("p:test") && note.contains("p:other")),
                    "{unseen}: {notes:?}");
            } else {
                assert!(notes.is_empty(), "{unseen}: {notes:?}");
            }
            let run = result.map_err(|refused| refused.error).unwrap();
            assert_eq!(run.outcome, "pass", "{unseen}");
            assert!(run.rows.contains(&Row::new(WT, "bin/codeteam-land", "absent")), "{unseen}");
            for (kind, name) in [
                (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, "."),
                (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
            ] {
                let row = Row::new(kind, name, "fixed");
                assert_eq!(run.group.iter().any(|(_, _, rows)| rows.contains(&row)), wide, "{unseen}: {row:?}");
            }
        });
        if result.is_err() { failed.push(unseen); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_keeps_a_scan_found_change_and_reads_the_watch() {
    const MARK_ERROR: &str = "cannot write or remove a mark in /tmp/jin-mark-run: permission denied";
    let mut failed = Vec::new();
    for (label, late, mark_error) in [("late report", true, None), ("mark error", false, Some(MARK_ERROR))] {
        let result = std::panic::catch_unwind(|| {
            let source = Source { top: "/repo".into(), ..Default::default() };
            let tracer = Fake::new([Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }]);
            let tracked = BTreeSet::new();
            let watch_read = std::sync::atomic::AtomicBool::new(false);
            let events = |_| {
                watch_read.store(true, std::sync::atomic::Ordering::Relaxed);
                cjin_rows::WatchedChanges { late, mark_error: mark_error.map(String::from), ..Default::default() }
            };
            let watcher = LegacyWatcher(&events);
            let ctx = Execution {
                config: &Default::default(), tracked: &tracked, evaluator: &source,
                state: Path::new("/state"), tracer: &tracer, tools: None,
                events: Some(&watcher),
                permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            };
            let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test.py::test".into() } };
            let command = Command {
                program: "python".into(), tool_run: true, cases: 1, ids: vec![case.id.clone()], file: case.file(), args: vec![], cwd: "/repo".into(), env: vec![],
                rows: vec![], graph: None, grace: Duration::ZERO, untracked: Vec::new(), rewrites: None,
            };
            let classify = |inputs: super::super::TraceInputs<'_>| {
                *inputs.changed = Some("src/x.py".into());
                Ok(())
            };
            let Err(refused) = execute(&ctx, &case, SystemTime::UNIX_EPOCH, command, classify, &|_| {}, &|_| {}, &|_| {}) else {
                panic!("{label}: expected refusal");
            };
            assert!(matches!(&refused.error.ending, Ending::Pending {
                message, fault: None, tracer_fault: false, unkept: Some(Unkept::Changed(file)), retry_on_change: None, ..
            } if message == "src/x.py changed while p:test ran; tests left: p:test (1)." && file == "src/x.py"),
                "{label}: {:?}", refused.error);
            assert!(watch_read.load(std::sync::atomic::Ordering::Relaxed), "{label}: watch not read");
            match mark_error {
                Some(cause) => assert!(matches!(refused.error.faults.as_slice(), [met]
                    if met.fault.reason == cjin_cases::NO_TEMP_FOLDER && met.cause == cause),
                    "{label}: {:?}", refused.error),
                None => assert!(refused.error.faults.is_empty(), "{label}: {:?}", refused.error),
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn execute_keeps_results_beside_an_untraced_program_and_holds_only_on_edit_or_refusal() {
    let lost = "child (ReadLost)";
    let unannounced = "/opt/helper (NotInjected)";
    assert_eq!(cjin_tracer::accepted_unseen(lost), None);
    let mut failed = Vec::new();
    for (label, code, output, unseen, scan, hold, expected, named) in [
        ("pass", 0, "1 passed in 0.01s", None, None, None, "pass", None),
        ("fail", 1, "1 failed in 0.01s", None, None, None, "fail", None),
        ("error", 1, "1 error in 0.01s", None, None, None, "error", None),
        ("edited", 0, "1 passed in 0.01s", None, None, Some("edited"), "Pending", None),
        ("unseen pass", 0, "1 passed in 0.01s", Some(lost), None, None, "pass", Some(lost)),
        ("unseen fail", 1, "1 failed in 0.01s", Some(lost), None, None, "fail", Some(lost)),
        ("unseen error", 1, "1 error in 0.01s", Some(lost), None, None, "error", Some(lost)),
        ("unannounced child", 1, "1 failed in 0.01s", Some(unannounced), None, None, "fail", Some(unannounced)),
        ("scan error", 0, "1 passed in 0.01s", None, Some("bad line 3"), None, "pass", Some("python could not be read: bad line 3")),
        ("edited and unseen", 0, "1 passed in 0.01s", Some(lost), None, Some("edited"), "Pending", Some(lost)),
        ("refused and unseen", 0, "1 passed in 0.01s", Some(lost), None, Some("refused"), "Pending", Some(lost)),
    ] {
        let result = std::panic::catch_unwind(|| {
            let trace = Traced { unseen: unseen.into_iter().map(String::from).collect(), ..Default::default() };
            let (result, notes, faults) = classify_run(1, Some(code), output, vec![], trace, |inputs| {
                match hold {
                    Some("edited") => *inputs.changed = Some("src/x.py".into()),
                    Some(_) => *inputs.refusal = Some("refused".into()),
                    None => {}
                }
                scan.map_or(Ok(()), |error| Err(error.to_owned()))
            });
            assert!(notes.is_empty(), "{label}: {notes:?}");
            match named {
                Some(part) => assert!(matches!(faults.as_slice(), [fault] if fault.starts_with("p:test: ") && fault.contains(part)),
                    "{label}: {faults:?}"),
                None => assert!(faults.is_empty(), "{label}: {faults:?}"),
            }
            let result = result.as_ref().map_err(|refused| &refused.error);
            match hold {
                Some(why) => {
                    let message = if why == "edited" { "src/x.py changed while p:test ran; tests left: p:test (1)." } else { why };
                    let expected = (why == "edited").then(|| Unkept::Changed("src/x.py".into()));
                    assert!(matches!(result, Err(RunError { ending: Ending::Pending {
                        fault: None, tracer_fault: false, retry_on_change: None, message: held, unkept, ..
                    }, .. }) if held == message && unkept == &expected), "{label}: {result:?}");
                }
                None => {
                    let run = result.unwrap();
                    assert_eq!(run.outcome, expected, "{label}");
                    for (kind, file) in [
                        (WT, "src/a.rs"), (WT, "docs/b.md"), (cjin_rows::LIST, "."), (cjin_rows::LIST, "src"), (cjin_rows::LIST, "docs"),
                    ] {
                        let row = Row::new(kind, file, "fixed");
                        assert!(!run.group.iter().any(|(_, _, rows)| rows.contains(&row)), "{label}: {row:?}");
                    }
                    assert!(run.rows.iter().any(|row| row.kind == WT && row.name == "bin/codeteam-land"), "{label}");
                }
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

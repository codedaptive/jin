// codechi:test zut
use super::{bound::Bound, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault, NO_PROGRESS, STORE_NOT_READY};
use cjin_report::{BoundLeft, Ran, Report, StopKind};
use cjin_runner::Budget;
use std::collections::BTreeSet;
use std::sync::atomic::Ordering;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

static SIGNAL_AT: LazyLock<Instant> = LazyLock::new(Instant::now);

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn a_forced_first_launch_that_does_not_fit_still_records_first() {
    let bound = Bound::new(Some(Duration::from_secs(20)), Instant::now()).with_stop(RUNNING);
    let need = Duration::from_secs(23);
    assert!(!bound.ready(need));
    assert!(!Budget::fits(&bound, need));

    let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
    bound.close(Some(bound.started), 1, 1, 0, &mut report);
    assert_eq!(report.exit, 4);
    let refusal = report.refusal.unwrap();
    assert!(refusal.contains("1 test runs were started, but the bound stopped 1 tests"), "{refusal}");
    assert!(!refusal.contains("Nothing was launched"), "{refusal}");
    assert!(!refusal.contains("tool fault: no-progress"), "{refusal}");
    assert_eq!(report.faults, [ToolFault::new(NO_PROGRESS, "a longer --within, or none")]);
    let findings = report.findings.join("\n");
    assert!(findings.contains("the first test was launched"), "{findings}");
    assert!(!findings.contains("; 1 test runs started"), "{findings}");

    let bound = Bound::new(Some(Duration::ZERO), Instant::now()).with_stop(RUNNING);
    let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
    bound.close(Some(bound.started), 0, 0, 0, &mut report);
    assert_eq!(report.exit, 4);
    assert!(report.refusal.unwrap().contains("0 test runs started"));
    assert!(!report.findings.iter().any(|line| line.contains("the first test was launched")));
}

#[test]
fn ready_records_nothing() {
    for (within, need, expected) in [
        (None, Duration::ZERO, true),
        (Some(Duration::from_secs(3600)), Duration::ZERO, true),
        (Some(Duration::from_secs(20)), Duration::from_secs(23), false),
    ] {
        let bound = Bound::new(within, Instant::now()).with_stop(RUNNING);
        assert_eq!(bound.ready(need), expected, "within={within:?}, need={need:?}");
        let mut report = Report { exit: 5, ..Report::default() };
        bound.close(None, 0, 0, 0, &mut report);
        assert_eq!(report.exit, 5, "within={within:?}, need={need:?}");
        assert!(report.refusal.is_none(), "within={within:?}, need={need:?}");
    }
}

#[test]
fn the_first_launch_leaves_the_count_to_a_no_progress_fault() {
    let counted = "the first test was launched 1.5 s after the start; 2 test runs started in this invocation.";
    for (faults, expected) in [
        (vec![ToolFault::new(NO_PROGRESS, "a longer --within, or none")], "the first test was launched 1.5 s after the start."),
        (vec![ToolFault::new(NO_PROGRESS, "a longer --within, or none"), ToolFault::test_file_missing()], "the first test was launched 1.5 s after the start."),
        (vec![ToolFault::test_file_missing()], counted),
        (vec![], counted),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(RUNNING);
        let row = format!("{faults:?}");
        let mut report = Report { exit: 4, faults, ..Report::default() };
        bound.close(Some(bound.started + Duration::from_millis(1500)), 2, 0, 0, &mut report);
        assert_eq!(report.findings, [expected], "{row}");
    }
    let bound = Bound::new(Some(Duration::from_secs(1)), Instant::now() - Duration::from_secs(2)).with_stop(RUNNING);
    let mut report = Report {
        exit: 5, remaining: 1,
        bound_left: BoundLeft { roots: vec![], tests: vec!["py:t".into()] },
        stop_line: Some("the bound passed; tests left: py:t (1).".into()),
        stop_kind: BTreeSet::from([StopKind::Bound]), ..Report::default()
    };
    bound.close(Some(bound.started + Duration::from_millis(500)), 2, 0, 0, &mut report);
    assert_eq!(report.exit, 4);
    assert_eq!(report.findings, ["the first test was launched 0.5 s after the start."]);
    let text = report.text();
    assert_eq!(text.matches("2 test runs started").count() + text.matches("2 test runs were started").count(), 1, "{text}");
}

#[test]
fn the_first_launch_precedes_a_held_stop() {
    let bound = Bound::new(None, Instant::now()).with_stop(STOPPED);
    let mut report = Report { exit: 4, faults: vec![ToolFault::test_file_missing()], ..Report::default() };
    bound.close(Some(bound.started), 2, 1, 0, &mut report);
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [
        "the first test was launched 0.0 s after the start; 2 test runs started in this invocation.",
        "Jin was told to stop; it ended 1 run and launched nothing more.",
    ]);
}

#[test]
fn close() {
    let mut failures = Vec::new();
    let git_stop = "git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    for (signal, launched, stopped, result, listings, initial, stop_text, total_unknown, expected, stop_token) in [
        (RUNNING, 1, 0, None, 0, 0, false, false, 0, None),
        (STOPPED, 0, 0, None, 0, 0, false, false, 5, Some("ended 0 runs")),
        (STOPPED, 1, 1, None, 0, 5, false, false, 5, Some("ended 1 run")),
        (RUNNING, 0, 0, None, 0, 5, false, false, 4, None),
        (RUNNING, 1, 1, None, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, None, 0, 5, false, false, 4, None),
        (RUNNING, 2, 0, None, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, Some(("pass", "r")), 0, 5, false, false, 5, None),
        (RUNNING, 1, 0, Some(("pass", "")), 0, 5, false, false, 4, None),
        (RUNNING, 2, 1, Some(("pass", "")), 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, Some(("skipped", "r")), 0, 5, false, false, 4, None),
        (RUNNING, 2, 1, Some(("skipped", "r")), 0, 5, false, false, 4, None),
        (RUNNING, 0, 0, None, 1, 5, false, false, 5, None),
        (RUNNING, 1, 1, None, 1, 5, false, false, 5, None),
        (RUNNING, 1, 0, None, 1, 5, false, false, 5, None),
        (RUNNING, 0, 0, None, 0, 5, true, false, 4, None),
        (STOPPED, 0, 0, None, 0, 5, false, true, 5, Some("ended 0 runs")),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        if launched == 0 {
            assert!(!bound.ready(Duration::ZERO));
        } else {
            assert!(!Budget::fits(&bound, Duration::ZERO));
        }
        let mut report = Report { exit: initial, remaining: usize::from(!total_unknown), total_unknown, ..Report::default() };
        if let Some((outcome, id)) = result {
            report.ran.push(Ran {
                case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
                outcome: outcome.into(), reason: None, seconds: Some(0.0), why_error: String::new(), result_id: id.into(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            });
        }
        if stop_text {
            report.findings.push(git_stop.to_owned());
        }
        bound.with_stop(signal).close(None, launched, stopped, listings, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        if expected == 4 {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(!refusal.contains("tool fault: no-progress"), "launched={launched}: {refusal}");
            assert_eq!(report.faults, [ToolFault::new(NO_PROGRESS, "a longer --within, or none")]);
            if launched == 0 {
                assert!(refusal.contains("0 test runs started"), "{refusal}");
                assert!(!refusal.contains("the bound passed"), "{refusal}");
            } else {
                let runs = if launched == 1 && stopped == 0 { "run was" } else { "runs were" };
                assert!(refusal.contains(&format!("{launched} test {runs} started")), "{refusal}");
                assert!(!refusal.contains("Nothing was launched"), "{refusal}");
                match (result, stopped) {
                    (Some(("pass", "")), _) => {
                        assert!(refusal.contains("no test result or listing was saved"), "{refusal}");
                        assert!(!refusal.contains("before any test ended") && !refusal.contains("none ended"), "{refusal}");
                    }
                    (_, 0) => {
                        assert!(refusal.contains("held back the next run"), "{refusal}");
                        assert!(refusal.contains("none ended with a result") && refusal.contains("no test result was saved"), "{refusal}");
                    }
                    _ => {
                        assert!(refusal.contains("stopped 1 test"), "{refusal}");
                        assert!(refusal.contains("before any test ended") && refusal.contains("nothing was saved"), "{refusal}");
                    }
                }
            }
            assert!(!refusal.starts_with("4:"));
        }
        let findings = report.shown_findings().map(String::as_str).collect::<Vec<_>>();
        if expected == 4 || stop_text {
            assert_eq!(findings, stop_text.then_some(git_stop).into_iter().collect::<Vec<_>>());
        }
        let lines = findings.join("\n");
        assert!(!lines.contains("Jin was told to stop; it ended"), "{lines}");
        assert_eq!(report.stop_line.is_some(), stop_token.is_some(), "{:?}", report.stop_line);
        if let Some(token) = stop_token {
            let told = report.stop_line.as_deref().unwrap_or_default();
            assert!(told.starts_with("Jin was told to stop; it ended ") && told.contains(token), "{told}");
        }
        assert!(!lines.contains("repeat: cjin prove --level zut --within 1s"), "{lines}");
    }
    for (row, listings, result_id, stopped, left, expected) in [
        ("launched without a saved result or listing", 0, None, 0, true, 4),
        ("finished but not saved", 0, Some(""), 0, true, 4),
        ("finished and saved", 0, Some("saved-result"), 0, true, 5),
        ("launched with a saved listing", 1, None, 0, true, 5),
        ("finished unsaved and another stopped with bound work left", 0, Some(""), 1, true, 4),
        ("finished unsaved and another stopped without bound work left", 0, Some(""), 1, false, 5),
    ] {
        let bound = Bound::new(Some(Duration::from_secs(1)), Instant::now() - Duration::from_secs(2)).with_stop(RUNNING);
        let mut report = Report { exit: 5, stop_kind: BTreeSet::from([StopKind::Bound]), ..Report::default() };
        if left {
            report.remaining = 1;
            report.bound_left.tests.push("py:t".into());
            report.stop_line = Some("the bound passed; tests left: py:t (1).".into());
        }
        if let Some(id) = result_id {
            report.ran.push(Ran {
                case: TestCase { id: "py:finished".into(), runner: "py".into(), kind: TestKind::Pytest { node: "finished".into() } },
                outcome: "pass".into(), reason: None, seconds: Some(0.0), why_error: String::new(), result_id: id.into(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            });
        }
        let launched = 1 + stopped;
        bound.close(None, launched, stopped, listings, &mut report);
        assert_eq!(report.exit, expected, "{row}");
        if expected == 4 {
            let text = report.text();
            assert!(text.contains(&format!("{launched} test run")) && !text.contains("Nothing was launched"), "{row}: {text}");
            assert_eq!(report.faults, [ToolFault::new(NO_PROGRESS, "a longer --within, or none")], "{row}: {text}");
            assert_eq!(text.matches("tool fault: no-progress").count(), 1, "{row}: {text}");
        } else {
            assert!(report.faults.is_empty(), "{row}");
        }
    }
    let core = "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting status was told to stop";
    let told = "Jin was told to stop; it ended 1 run and launched nothing more.";
    for (stop_line, line_after, total_unknown, bound_left, expected) in [
        (None, told, true, BoundLeft::default(), Vec::<&str>::new()),
        (Some(core), core, true, BoundLeft::default(), vec![]),
        (None, told, false, BoundLeft { roots: vec!["py:b".into()], tests: vec![] }, vec![]),
        (Some(core), core, false, BoundLeft { roots: vec!["py:b".into()], tests: vec![] }, vec![]),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(STOPPED);
        let mut report = Report {
            exit: 5, total_unknown, bound_left, stop_line: stop_line.map(str::to_owned),
            stop_kind: stop_line.into_iter().map(|_| StopKind::Told).collect(),
            ..Report::default()
        };
        bound.close(None, 1, 1, 0, &mut report);
        let row = format!("{stop_line:?} total_unknown={total_unknown}");
        let findings = report.shown_findings().map(String::as_str).collect::<Vec<_>>();
        if findings != expected {
            failures.push(format!("{row}: expected {expected:?}, got {findings:?}"));
        }
        assert_eq!(report.stop_line.as_deref(), Some(line_after), "{row}");
        assert_eq!(report.stop_kept, None, "{row}");
        assert_eq!(report.exit, 5, "{row}");
        assert!(bound.said.load(Ordering::Relaxed), "{row}");
    }
    for (faults, stop_line, initial, expected, text) in [
        (vec![ToolFault::test_file_missing()], None, 5, 4, vec![
            "finding: Jin was told to stop; it ended 1 run and launched nothing more.",
            "0 tests: 0 answered, 0 ran, 0 remaining. exit 4",
            "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it",
        ]),
        (vec![ToolFault::new("git", "the same command once git answers"), ToolFault::test_file_missing()], Some(core), 4, 4, vec![
            "0 tests: 0 answered, 0 ran, 0 remaining. exit 4",
            "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting status was told to stop",
            "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it",
            "tool fault: git; slower path: the same command once git answers",
        ]),
        (vec![], None, 5, 5, vec![
            "0 tests: 0 answered, 0 ran, 0 remaining. exit 5",
            "Jin was told to stop; it ended 1 run and launched nothing more.",
        ]),
    ] {
        let mut report = Report {
            exit: initial, faults, stop_line: stop_line.map(str::to_owned),
            stop_kind: stop_line.into_iter().map(|_| StopKind::Told).collect(), ..Report::default()
        };
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(None, 1, 1, 0, &mut report);
        assert_eq!(report.exit, expected, "{text:?}");
        assert_eq!(report.text().lines().collect::<Vec<_>>(), text);
    }
    let unkept = "Jin was told to stop; 1 run ended. Run the same command again to do the work. What finished is not kept.";
    let ran = "py:z/test_b.py::test_b was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (row, finding, expected) in [
        ("core's call line in findings", unkept, vec![unkept]),
        ("only a run's own told line", ran, vec![ran, "Jin was told to stop; it ended 1 run and launched nothing more."]),
    ] {
        let mut report = Report {
            exit: 4, stop_kind: BTreeSet::from([StopKind::Told]), stop_kept: Some(false), findings: vec![finding.to_owned()],
            faults: vec![ToolFault::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")],
            ..Report::default()
        };
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(None, 1, 1, 0, &mut report);
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected, "{row}");
        assert_eq!((report.exit, report.stop_line.as_deref()), (4, None), "{row}");
    }
    let bound_line = "the bound passed; tests left: py:t (1). cut.";
    let not_proven = "not proven: py:t zut. prove --level zut proves it.";
    for (row, kind, stop_line, finding, initial, expected) in [
        ("a bound call line, then a signal", StopKind::Bound, bound_line, None, 5, vec![told]),
        ("core's told line displaced by a not-proven stop", StopKind::NotProven, not_proven, Some(core), 1, vec![core]),
        ("core's told line displaced by a failure", StopKind::Failed, "ran fail py:t", Some(core), 1, vec![core]),
    ] {
        let mut report = Report {
            exit: initial, total_unknown: true, stop_kind: BTreeSet::from([kind]), stop_line: Some(stop_line.to_owned()),
            findings: finding.map(str::to_owned).into_iter().collect(), ..Report::default()
        };
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(None, 1, 1, 0, &mut report);
        let findings = report.shown_findings().map(String::as_str).collect::<Vec<_>>();
        if findings != expected {
            failures.push(format!("{row}: expected {expected:?}, got {findings:?}"));
        }
        assert_eq!((report.exit, report.stop_kind, report.stop_line.as_deref()), (initial, BTreeSet::from([kind]), Some(stop_line)), "{row}");
    }
    for (row, signal, stop_kind) in [
        ("a signal met after core's told snapshot", STOPPED, None),
        ("a told stop with no signal", RUNNING, Some(StopKind::Told)),
    ] {
        let mut report = Report { told: false, stop_kind: BTreeSet::from_iter(stop_kind), ..Report::default() };
        assert_eq!(cjin_report::finish::exit_code(&report), 0, "{row}");
        Bound::new(None, Instant::now()).with_stop(signal).close(None, 1, 1, 0, &mut report);
        assert_eq!(report.exit, 5, "{row}");
        assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more."), "{row}");
    }
    let row = "a told exit 1 with a denied launch gets no no-progress";
    let bound = Bound::new(Some(Duration::from_secs(20)), Instant::now()).with_stop(RUNNING);
    assert!(bound.ready(Duration::ZERO), "{row}");
    assert!(!Budget::fits(&bound, Duration::from_secs(23)), "{row}");
    let mut report = Report { exit: 1, remaining: 1, stop_kind: BTreeSet::from([StopKind::Told]), ..Report::default() };
    bound.close(None, 0, 0, 0, &mut report);
    assert_eq!(report.exit, 1, "{row}");
    assert_eq!(report.refusal, None, "{row}");
    assert!(!report.faults.iter().any(|fault| fault.reason == NO_PROGRESS), "{row}");
    for (row, within, listings_saved, expected) in [
        ("signal at the bound, nothing saved", 10, 0, 4),
        ("signal after the bound, nothing saved", 9, 0, 4),
        ("signal after the bound, listing saved", 9, 1, 5),
    ] {
        let mut bound = Bound::new(Some(Duration::from_secs(within)), *SIGNAL_AT - Duration::from_secs(10)).with_stop(STOPPED);
        bound.stop_requested_at = || Some(*SIGNAL_AT);
        let bound_line = "the bound passed; tests left: py:z/test_a.py::test_a (1).";
        let mut report = Report {
            exit: 5, remaining: 1,
            bound_left: BoundLeft { roots: vec![], tests: vec!["py:z/test_a.py::test_a".into()] },
            stop_line: Some(bound_line.into()), stop_kind: BTreeSet::from([StopKind::Bound]),
            ..Report::default()
        };
        bound.close(None, 1, 1, listings_saved, &mut report);
        assert_eq!(report.exit, expected, "{row}");
        assert!(report.shown_findings().any(|line| line.starts_with("Jin was told to stop;")), "{row}: {}", report.text());
        if expected == 4 {
            let text = report.text();
            let told = text.find("Jin was told to stop;").unwrap_or_else(|| panic!("{row}: {text}"));
            let fault = text.find("tool fault: no-progress").unwrap_or_else(|| panic!("{row}: {text}"));
            assert!(told < fault, "{row}: {text}");
            assert_eq!(text.matches("tool fault: no-progress").count(), 1, "{row}: {text}");
        } else {
            assert_eq!(report.stop_line.as_deref(), Some(bound_line), "{row}");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

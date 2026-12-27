// codechi:test zut
use super::{bound::Bound, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault, NO_PROGRESS, STORE_NOT_READY};
use cjin_report::{BoundLeft, Ran, Report, StopKind};
use std::collections::BTreeSet;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn fits() {
    for within in [None, Some(Duration::from_secs(3600))] {
        for (signal, expected) in [(STOPPED, false), (RUNNING, true)] {
            let bound = Bound::new(within, Instant::now()).with_stop(signal);
            assert_eq!(bound.fits(Duration::ZERO), expected, "fits {within:?} {expected}");
        }
    }
}

#[test]
fn a_forced_first_launch_that_does_not_fit_still_records_first() {
    let bound = Bound::new(Some(Duration::from_secs(20)), Instant::now()).with_stop(RUNNING);
    let need = Duration::from_secs(23);
    assert!(!bound.ready(need));
    assert!(!bound.fits(need));
    assert!(bound.first.get().is_none());
    bound.launched();
    assert!(bound.first.get().is_some());

    let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
    bound.close(1, 1, 0, &mut report);
    assert_eq!(report.exit, 4);
    let refusal = report.refusal.unwrap();
    assert!(refusal.contains("1 test runs were started, but the bound stopped 1 tests"), "{refusal}");
    assert!(!refusal.contains("Nothing was launched"), "{refusal}");
    assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "{refusal}");
    let findings = report.findings.join("\n");
    assert!(findings.contains("the first test was launched"), "{findings}");
    assert!(!findings.contains("; 1 test runs started"), "{findings}");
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
        assert!(bound.first.get().is_none(), "within={within:?}, need={need:?}");
        let mut report = Report { exit: 5, ..Report::default() };
        bound.close(0, 0, 0, &mut report);
        assert_eq!(report.exit, 5, "within={within:?}, need={need:?}");
        assert!(report.refusal.is_none(), "within={within:?}, need={need:?}");
    }
}

#[test]
fn launched_keeps_the_first_time() {
    let bound = Bound::new(None, Instant::now()).with_stop(RUNNING);
    bound.launched();
    let first = *bound.first.get().unwrap();
    bound.launched();
    assert_eq!(bound.first.get(), Some(&first));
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
        bound.first.set(Duration::from_millis(1500)).unwrap();
        let row = format!("{faults:?}");
        let mut report = Report { exit: 4, faults, ..Report::default() };
        bound.close(2, 0, 0, &mut report);
        assert_eq!(report.findings, [expected], "{row}");
    }
}

#[test]
fn close() {
    let mut failures = Vec::new();
    let git_stop = "git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    for (signal, launched, ended, saved, listings, initial, stop_text, total_unknown, expected, stop_token) in [
        (RUNNING, 1, 0, false, 0, 0, false, false, 0, None),
        (STOPPED, 0, 0, false, 0, 0, false, false, 5, Some("ended 0 runs")),
        (STOPPED, 1, 1, false, 0, 5, false, false, 5, Some("ended 1 run")),
        (RUNNING, 0, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 1, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 2, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, true, 0, 5, false, false, 5, None),
        (RUNNING, 0, 0, false, 1, 5, false, false, 5, None),
        (RUNNING, 1, 1, false, 1, 5, false, false, 5, None),
        (RUNNING, 1, 0, false, 1, 5, false, false, 5, None),
        (RUNNING, 0, 0, false, 0, 5, true, false, 4, None),
        (STOPPED, 0, 0, false, 0, 5, false, true, 5, Some("ended 0 runs")),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        if launched == 0 {
            assert!(!bound.ready(Duration::ZERO));
        } else {
            assert!(!bound.fits(Duration::ZERO));
        }
        let mut report = Report { exit: initial, remaining: usize::from(!total_unknown), total_unknown, ..Report::default() };
        if saved {
            report.ran.push(Ran {
                case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
                outcome: "pass".into(), reason: None, seconds: 0.0, why_error: String::new(), result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            });
        }
        if stop_text {
            report.findings.push(git_stop.to_owned());
        }
        bound.with_stop(signal).close(launched, ended, listings, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        if expected == 4 {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "launched={launched}: {refusal}");
            if launched == 0 {
                assert!(refusal.contains("0 test runs started"), "{refusal}");
                assert!(!refusal.contains("the bound passed"), "{refusal}");
            } else {
                let runs = if launched == 1 && ended == 0 { "run was" } else { "runs were" };
                assert!(refusal.contains(&format!("{launched} test {runs} started")), "{refusal}");
                assert!(!refusal.contains("Nothing was launched"), "{refusal}");
            }
            assert!(!refusal.starts_with("4:"));
        }
        if expected == 4 || stop_text {
            assert_eq!(report.findings, stop_text.then_some(git_stop).into_iter().collect::<Vec<_>>());
        }
        let lines = report.findings.join("\n");
        assert!(!lines.contains("Jin was told to stop; it ended"), "{lines}");
        assert_eq!(report.stop_line.is_some(), stop_token.is_some(), "{:?}", report.stop_line);
        if let Some(token) = stop_token {
            let told = report.stop_line.as_deref().unwrap_or_default();
            assert!(told.starts_with("Jin was told to stop; it ended ") && told.contains(token), "{told}");
        }
        assert!(!lines.contains("repeat: cjin prove --level zut --within 1s"), "{lines}");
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
        bound.close(1, 1, 0, &mut report);
        let row = format!("{stop_line:?} total_unknown={total_unknown}");
        if report.findings != expected {
            failures.push(format!("{row}: expected {expected:?}, got {:?}", report.findings));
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
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(1, 1, 0, &mut report);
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
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(1, 1, 0, &mut report);
        assert_eq!(report.findings, expected, "{row}");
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
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(1, 1, 0, &mut report);
        if report.findings != expected {
            failures.push(format!("{row}: expected {expected:?}, got {:?}", report.findings));
        }
        assert_eq!((report.exit, report.stop_kind, report.stop_line.as_deref()), (initial, BTreeSet::from([kind]), Some(stop_line)), "{row}");
    }
    for (row, signal, stop_kind) in [
        ("a signal met after core's told snapshot", STOPPED, None),
        ("a told stop with no signal", RUNNING, Some(StopKind::Told)),
    ] {
        let mut report = Report { told: false, stop_kind: BTreeSet::from_iter(stop_kind), ..Report::default() };
        assert_eq!(cjin_report::finish::exit_code(&report), 0, "{row}");
        Bound::new(None, Instant::now()).with_stop(signal).close(1, 1, 0, &mut report);
        assert_eq!(report.exit, 5, "{row}");
        assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more."), "{row}");
    }
    let row = "a told exit 1 with a denied launch gets no no-progress";
    let bound = Bound::new(Some(Duration::from_secs(20)), Instant::now()).with_stop(RUNNING);
    assert!(bound.ready(Duration::ZERO), "{row}");
    assert!(!bound.fits(Duration::from_secs(23)), "{row}");
    let mut report = Report { exit: 1, remaining: 1, stop_kind: BTreeSet::from([StopKind::Told]), ..Report::default() };
    bound.close(0, 0, 0, &mut report);
    assert_eq!(report.exit, 1, "{row}");
    assert_eq!(report.refusal, None, "{row}");
    assert!(!report.faults.iter().any(|fault| fault.reason == NO_PROGRESS), "{row}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// codechi:test zut
use super::interrupted;
use cjin_runner::{Ending, RunError, TestRun, Waited};
use std::time::{Duration, Instant};

fn a_run() -> TestRun {
    TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(),
        outcome: "pass".into(), reason: None, why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        leftovers: vec![], input_gap: 0, rows: vec![], group: None, untracked: vec![], fault: None,
    }
}

#[test]
fn a_bound_stop_keeps_finished_cases_and_carries_no_fault() {
    let kept = vec![Some(a_run()), None];
    for (name, waited, by_bound, input_error) in [
        ("wait error at the bound", Waited::Bound, true, None),
        ("wait error past a shorter test limit", Waited::Bound, false, None),
        ("coverage failed", Waited::Bound, true, Some(RunError::from(Ending::Fatal("coverage".into())))),
        ("inputs moved", Waited::Bound, false, Some(RunError::from(Ending::Pending {
            message: "inputs moved".into(), fault: None, tracer_fault: false, unkept: Some(cjin_runner::Unkept::Changed("x".into())),
            retry_on_change: None, reads: vec![],
        }))),
        ("ordinary bound", Waited::Limit, true, None),
    ] {
        let result = interrupted(waited, by_bound, "case-a", Duration::from_secs(2), Instant::now(), None, || input_error, || kept.clone());
        let Some(RunError { ending: Ending::Bounded { message, stop }, kept: actual, faults, .. }) = result else { panic!("{name}: {result:?}") };
        assert_eq!(stop, cjin_runner::StopKind::Bound, "{name}");
        assert_eq!(actual, kept, "{name}");
        assert!(faults.is_empty(), "{name}: {faults:?}");
        assert!(message.contains("case-a") && message.contains("--within") && !message.contains("wait failed"), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn an_own_exit_after_a_stop_with_a_test_left_is_the_stop_before_an_input_error() {
    let input_error = RunError::unknown("swift:test");
    for (name, told, ended, stopped) in [
        ("a test left unfinished", Some(Instant::now()), vec![None], true),
        ("every test finished", Some(Instant::now()), vec![Some(a_run())], false),
        ("no stop", None, vec![None], false),
    ] {
        let exited = Waited::Exited(std::os::unix::process::ExitStatusExt::from_raw(3 << 8));
        let result = interrupted(
            exited, false, "swift:test", Duration::from_secs(1), Instant::now(), told, || Some(input_error.clone()), || ended,
        );
        if stopped {
            assert!(matches!(result, Some(RunError { ending: Ending::Bounded { stop: cjin_runner::StopKind::Ended, .. }, .. })), "{name}: {result:?}");
        } else {
            assert_eq!(result.as_ref(), Some(&input_error), "{name}");
        }
    }
}

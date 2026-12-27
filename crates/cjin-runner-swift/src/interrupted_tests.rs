// codechi:test zut
use super::interrupted;
use cjin_runner::{MetFault, RunError, TestRun, Waited};
use std::time::{Duration, Instant};

fn a_run() -> TestRun {
    TestRun {
        outcome: "pass".into(), reason: None, why: String::new(), output: String::new(), duration_ms: 1,
        leftovers: vec![], input_gap: 0, rows: vec![], group: None, untracked: vec![],
    }
}

#[test]
fn a_bound_stop_keeps_finished_cases_and_only_a_wait_error_carries_a_fault() {
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", Instant::now());
    let kept = vec![Some(a_run()), None];
    for (name, waited, by_bound, input_error, expected) in [
        ("wait error at the bound", Waited::Bound(met.clone()), true, None, Some(&met)),
        ("wait error past a shorter test limit", Waited::Bound(met.clone()), false, None, Some(&met)),
        ("coverage failed", Waited::Bound(met.clone()), true, Some(RunError::Fatal("coverage".into())), Some(&met)),
        ("inputs moved", Waited::Bound(met.clone()), false, Some(RunError::Pending {
            message: "inputs moved".into(), fault: None, tracer_fault: false, tree_changed: true,
            retry_on_change: None, reads: vec![],
        }), Some(&met)),
        ("ordinary bound", Waited::Limit, true, None, None),
    ] {
        let result = interrupted(waited, by_bound, "case-a", Duration::from_secs(2), Instant::now(), None, || input_error, || kept.clone());
        let Some(RunError::Bounded { message, stop, kept: actual, fault }) = result else { panic!("{name}: {result:?}") };
        assert_eq!(stop, cjin_runner::StopKind::Bound, "{name}");
        assert_eq!(actual, kept, "{name}");
        assert_eq!(fault.as_ref(), expected, "{name}");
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
            assert!(matches!(result, Some(RunError::Bounded { stop: cjin_runner::StopKind::Ended, .. })), "{name}: {result:?}");
        } else {
            assert_eq!(result.as_ref(), Some(&input_error), "{name}");
        }
    }
}

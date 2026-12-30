use super::*;

#[test]
fn swift_cut_carries_the_stop_kind() {
    for (waited, expected) in [(Waited::Limit, StopKind::Bound), (Waited::Told, StopKind::Ended)] {
        let error = cut("swift:test", waited, true, Duration::from_secs(1), Instant::now(), Some(Instant::now()), || (), || vec![None]);
        let Some(RunError { ending: Ending::Bounded { stop, .. }, kept, .. }) = error else { panic!("{error:?}") };
        assert_eq!(stop, expected);
        assert_eq!(kept, [None]);
    }
}

#[test]
fn swift_cut_kind_names_the_end_that_came_first() {
    let base = Instant::now();
    let at = |second| base + Duration::from_secs(second);
    for (label, waited, by_bound, deadline, limited, told, expected) in [
        ("bound, then a stop a second later", Waited::Told, true, Some(1), 1, Some(2), Some(StopKind::Bound)),
        ("stop strictly first", Waited::Told, true, Some(2), 2, Some(1), Some(StopKind::Ended)),
        ("bound passed first but did not limit the run", Waited::Told, false, Some(1), 9, Some(2), Some(StopKind::Ended)),
        ("limit at the bound, stop strictly first", Waited::Limit, true, Some(2), 2, Some(1), Some(StopKind::Ended)),
        ("limit at the bound, stop at the same instant", Waited::Limit, true, Some(2), 2, Some(2), Some(StopKind::Bound)),
        ("the test's own limit, stop strictly first", Waited::Limit, false, None, 2, Some(1), Some(StopKind::Ended)),
        ("the test's own limit, stop at the same instant", Waited::Limit, false, None, 2, Some(2), None),
        ("the test's own limit, then a stop", Waited::Limit, false, None, 2, Some(3), None),
        ("the test's own limit, no stop", Waited::Limit, false, None, 2, None, None),
    ] {
        assert_eq!(cut_kind(&waited, false, by_bound, deadline.map(at), at(limited), told.map(at)), expected, "{label}");
    }
}

#[cfg(unix)]
#[test]
fn swift_cut_kind_takes_an_own_exit_after_a_stop_as_the_stop_only_when_a_test_was_left() {
    let exited = Waited::Exited(std::os::unix::process::ExitStatusExt::from_raw(3 << 8));
    let base = Instant::now();
    let at = |second| base + Duration::from_secs(second);
    for (label, cut_short, by_bound, deadline, limited, told, expected) in [
        ("an own exit after a stop with a test left unfinished is the stop", true, false, None, 9, Some(2), Some(StopKind::Ended)),
        ("an own exit after a stop with a test left, the bound first", true, true, Some(1), 1, Some(2), Some(StopKind::Bound)),
        ("an own exit after a stop with every test finished is the run's", false, false, None, 9, Some(2), None),
        ("an own exit with no stop", true, false, None, 9, None, None),
    ] {
        assert_eq!(cut_kind(&exited, cut_short, by_bound, deadline.map(at), at(limited), told.map(at)), expected, "{label}");
    }
}

#[cfg(unix)]
#[test]
fn swift_cut_keeps_what_finished_and_counts_once_an_own_exit_after_a_stop_with_a_test_left() {
    let run = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(),
        outcome: "pass".into(), reason: None, why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        leftovers: vec![], input_gap: 0, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let left = vec![Some(run.clone()), None];
    for (label, told, ended, expected, counted, read) in [
        ("a test left unfinished", Some(Instant::now()), left.clone(), Some((StopKind::Ended, left)), 1, true),
        ("every test finished", Some(Instant::now()), vec![Some(run)], None, 0, true),
        ("no stop", None, vec![None], None, 0, false),
    ] {
        let exited = Waited::Exited(std::os::unix::process::ExitStatusExt::from_raw(3 << 8));
        let count = std::cell::Cell::new(0);
        let asked = std::cell::Cell::new(false);
        let error = cut(
            "swift:test", exited, false, Duration::from_secs(1), Instant::now(), told, || count.set(count.get() + 1),
            || {
                asked.set(true);
                ended
            },
        );
        let stopped = match error {
            Some(RunError { ending: Ending::Bounded { stop, .. }, kept, .. }) => Some((stop, kept)),
            None => None,
            other => panic!("{label}: {other:?}"),
        };
        assert_eq!(stopped, expected, "{label}");
        assert_eq!(count.get(), counted, "{label}");
        assert_eq!(asked.get(), read, "{label}");
    }
}

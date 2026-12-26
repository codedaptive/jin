use super::*;

#[test]
fn swift_cut_carries_the_stop_kind() {
    for (waited, expected) in [(Waited::Limit, StopKind::Bound), (Waited::Told, StopKind::Ended)] {
        let error = cut("swift:test", waited, true, Duration::from_secs(1), Instant::now(), || vec![None]);
        let Some(RunError::Bounded { stop, kept, .. }) = error else { panic!("{error:?}") };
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
        assert_eq!(cut_kind(&waited, by_bound, deadline.map(at), at(limited), told.map(at)), expected, "{label}");
    }
}

// codechi:test zut
use super::reached_bound;
use std::time::{Duration, Instant};

#[test]
fn only_a_reached_deadline_anchors_the_window_at_the_cut() {
    let start = Instant::now();
    let cut = start + Duration::from_secs(1);
    for (deadline, now, expected) in [
        (None, start, None),
        (Some(cut), start, None),
        (Some(cut), cut, Some(cut)),
        (Some(cut), cut + Duration::from_secs(1), Some(cut)),
    ] {
        assert_eq!(reached_bound(deadline, now), expected, "deadline={deadline:?} now={now:?}");
    }
}

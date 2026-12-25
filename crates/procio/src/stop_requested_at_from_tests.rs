use crate::stop_requested_at_from::stop_requested_at_from;
use std::time::{Duration, Instant};

#[test]
fn stop_requested_at_from_converts_raw_clock_readings() {
    let now = Instant::now();
    for (now_ns, first_ns, expected) in [
        (5_000_000_000, 0, None),
        (5_000_000_000, 3_000_000_000, Some(now - Duration::from_secs(2))),
        (5_000_000_000, 5_000_000_000, Some(now)),
        (5_000_000_000, 4_999_999_999, Some(now - Duration::from_nanos(1))),
        (5_000_000_000, 6_000_000_000, Some(now)),
    ] {
        assert_eq!(stop_requested_at_from(now, now_ns, first_ns), expected, "now_ns={now_ns}, first_ns={first_ns}");
    }
    assert!(stop_requested_at_from(now, u64::MAX, 1).is_some(), "a recorded stop is never none");
}

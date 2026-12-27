// codechi:test zut
use super::stop_by;
use std::time::{Duration, Instant};

#[test]
fn stop_by_includes_a_stop_at_the_end() {
    let end = Instant::now();
    for (name, at, expected) in [
        ("before the end", end - Duration::from_secs(1), true),
        ("at the end", end, true),
        ("after the end", end + Duration::from_secs(1), false),
    ] {
        assert_eq!(stop_by(at, end), expected, "{name}");
    }
}

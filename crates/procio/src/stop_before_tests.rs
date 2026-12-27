// codechi:test zut
use super::stop_before;
use std::time::{Duration, Instant};

#[test]
fn stop_before_excludes_a_stop_at_the_end() {
    let end = Instant::now();
    for (name, at, expected) in [
        ("before the end", end - Duration::from_secs(1), true),
        ("at the end", end, false),
        ("after the end", end + Duration::from_secs(1), false),
    ] {
        assert_eq!(stop_before(at, end), expected, "{name}");
    }
}

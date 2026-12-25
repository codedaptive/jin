// codechi:test zut
use crate::past_bound;
use std::time::{Duration, Instant};

#[test]
fn only_an_end_seen_strictly_after_the_bound_is_past_it() {
    let end = Instant::now();
    let second = Duration::from_secs(1);
    for (name, seen, bound, expected) in [
        ("after the bound", end + Duration::from_millis(1), Some(end), true),
        ("at the bound", end, Some(end), false),
        ("before the bound", end, Some(end + second), false),
        ("no bound", end + second, None, false),
    ] {
        assert_eq!(past_bound(seen, bound), expected, "{name}");
    }
}

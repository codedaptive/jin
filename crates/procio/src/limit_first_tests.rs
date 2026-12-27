// codechi:test zut
use super::limit_first;
use std::time::{Duration, Instant};

#[test]
fn the_own_limit_wins_unless_a_stop_was_requested_strictly_before_it() {
    let end = Instant::now();
    let before = end - Duration::from_secs(1);
    let after = end + Duration::from_secs(1);
    for (name, limit, stop, seen, expected) in [
        ("no limit", None, None, after, false),
        ("seen before the limit", Some(end), None, before, false),
        ("seen at the limit", Some(end), None, end, true),
        ("seen after the limit without a stop", Some(end), None, after, true),
        ("a failed wait first met past the own limit is the limit's", Some(end), None, after, true),
        ("stop strictly before the limit", Some(end), Some(before), after, false),
        ("stop at the limit", Some(end), Some(end), after, true),
        ("stop after the limit", Some(end), Some(after), after, true),
    ] {
        assert_eq!(limit_first(limit, stop, seen), expected, "{name}");
    }
}

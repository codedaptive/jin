// codechi:test zut
use crate::ended_after_stop;
use std::time::{Duration, Instant};

#[test]
fn only_an_end_seen_at_or_after_the_request_or_never_seen_counts_as_ended() {
    let requested = Instant::now();
    let second = Duration::from_secs(1);
    for (name, seen, requested_at, expected) in [
        ("no request", Some(requested + second), None, false),
        ("after the request", Some(requested + second), Some(requested), true),
        ("at the request", Some(requested), Some(requested), true),
        ("before the request", Some(requested), Some(requested + second), false),
        ("no end seen", None, Some(requested), true),
        ("no request and no end seen", None, None, false),
    ] {
        assert_eq!(ended_after_stop(seen, requested_at), expected, "{name}");
    }
}

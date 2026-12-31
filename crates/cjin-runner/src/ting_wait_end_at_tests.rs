use super::ting_wait_end_at;
use std::time::{Duration, Instant};

#[test]
fn ting_wait_end_at_uses_anchor_or_now() {
    let t = Instant::now();
    let cases = [
        ("no anchor", None, t, t + Duration::from_secs(300)),
        ("anchor ignores later now", Some(t), t + Duration::from_secs(600), t + Duration::from_secs(300)),
    ];
    for (label, anchor, now, expected) in cases {
        assert_eq!(ting_wait_end_at(anchor, now), expected, "{label}");
    }
}

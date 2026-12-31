// codechi:test zut
use super::kept_since;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn kept_since_drops_a_change_before_its_margin() {
    let start = UNIX_EPOCH + Duration::from_secs(1_000_000);
    let rows = [
        ("before the margin", Some(start - Duration::from_secs(3)), false),
        (
            "just before the 100 ms margin",
            Some(start - Duration::from_millis(100) - Duration::from_nanos(100)),
            false,
        ),
        ("inside the margin", Some(start - Duration::from_secs(1)), true),
        ("at the margin edge", Some(start - Duration::from_secs(2)), true),
        ("at the start", Some(start), true),
        ("after the start", Some(start + Duration::from_secs(1)), true),
        ("gone", None, true),
        ("no change time", None, true),
        ("fine-grained 150 ms before", Some(start - Duration::from_millis(150)), false),
        ("fine-grained 50 ms before", Some(start - Duration::from_millis(50)), true),
        ("whole-second 1 s before", Some(start - Duration::from_secs(1)), true),
        ("whole-second 3 s before", Some(start - Duration::from_secs(3)), false),
    ];
    for (label, changed, expected) in rows {
        assert_eq!(kept_since(changed, start), expected, "{label}");
    }
}

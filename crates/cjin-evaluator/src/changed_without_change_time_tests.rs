// codechi:test zut
use super::changed_without_change_time;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn changed_without_change_time_uses_hash_and_modified_time() {
    let started = UNIX_EPOCH + Duration::from_millis(1_000_000_500);
    let whole_start = UNIX_EPOCH + Duration::from_secs(1_000_000);
    let old = Some(started - Duration::from_secs(1000));
    let unreadable = format!("{}3:", cjin_rows::UNREADABLE);
    let cases = [
        ("old same hash", "blob-a", "blob-a", Some(started - Duration::from_millis(150)), started, false),
        ("a to b to a", "blob-a", "blob-a", Some(started), started, true),
        ("different hash", "blob-a", "blob-b", old, started, true),
        ("fine margin", "blob-a", "blob-a", Some(started - Duration::from_millis(50)), started, true),
        ("coarse margin", "blob-a", "blob-a", Some(whole_start - Duration::from_secs(1)), whole_start, true),
        ("undatable", "blob-a", "blob-a", None, started, true),
        ("unreadable", unreadable.as_str(), unreadable.as_str(), old, started, true),
        ("unchecked", cjin_rows::UNCHECKED, "blob-a", old, started, true),
    ];
    for (label, stored, now, modified, started, expected) in cases {
        assert_eq!(changed_without_change_time(stored, now, modified, started), expected, "{label}");
    }
}

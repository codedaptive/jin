use super::own_write_unchanged;
use crate::OwnWrite;
use std::time::{Duration, SystemTime};

#[test]
fn own_write_unchanged_compares_bytes_and_mode_of_a_call_that_ended_before_the_start() {
    let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let unreadable = format!("{}x", cjin_rows::UNREADABLE);
    let absent = cjin_rows::ABSENT;
    let mut failed = Vec::new();
    for (label, recorded, ended, hash, mode, expected) in [
        ("same bytes and mode", "lock", 5, "lock", Some(0o644), Some(true)),
        ("other bytes", "lock", 5, "other", Some(0o644), Some(false)),
        ("other mode", "lock", 5, "lock", Some(0o600), Some(false)),
        ("mode unreadable", "lock", 5, "lock", None, Some(false)),
        ("file absent now", "lock", 5, absent, Some(0o644), Some(false)),
        ("absent in the record and now", absent, 5, absent, Some(0o644), Some(false)),
        ("unreadable in the record and now", unreadable.as_str(), 5, unreadable.as_str(), Some(0o644), Some(false)),
        ("ended at the start", "lock", 10, "lock", Some(0o644), None),
        ("ended after the start", "lock", 12, "lock", Some(0o644), None),
    ] {
        let record = OwnWrite { hash: recorded.into(), mode: 0o644, ended: at(ended) };
        let actual = own_write_unchanged(&record, at(10), hash, mode);
        if actual != expected { failed.push(format!("{label}: {actual:?}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

use super::own_write_unchanged;
use crate::{OwnWrite, Written};
use std::time::{Duration, SystemTime};

#[test]
fn own_write_unchanged_compares_the_current_write_with_the_call_record() {
    let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let unreadable = format!("{}x", cjin_rows::UNREADABLE);
    let mut failed = Vec::new();
    for (label, recorded, ended, hash, written, expected) in [
        ("same bytes and mode", "lock", 5, "lock", Some((4, 0o644)), Some(true)),
        ("other bytes", "lock", 5, "other", Some((4, 0o644)), Some(false)),
        ("other mode", "lock", 5, "lock", Some((4, 0o600)), Some(false)),
        ("absent now", "lock", 5, cjin_rows::ABSENT, None, None),
        ("written after the call ended", "lock", 5, "lock", Some((6, 0o644)), None),
        ("call ended after the run's start", "lock", 12, "lock", Some((11, 0o644)), Some(true)),
        ("unreadable in record and now", unreadable.as_str(), 5, unreadable.as_str(), Some((4, 0o644)), Some(false)),
    ] {
        let record = OwnWrite { hash: recorded.into(), mode: 0o644, ended: at(ended) };
        let written = written.map(|(changed, mode)| Written { changed: at(changed), identity: (1, 7), size: 9, mode });
        let actual = own_write_unchanged(&record, written, hash);
        if actual != expected { failed.push(format!("{label}: {actual:?}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

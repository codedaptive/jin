use super::split;
use cjin_execution::{OwnWrite, Written};
use cjin_rows::{Row, STAT, WT};
use std::time::{Duration, SystemTime};

#[test]
fn split_leaves_out_an_own_lock_only_when_its_record_dates_it_unchanged() {
    const LOCK: &str = "Cargo.lock";
    let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let source = Row::new(WT, "src/lib.rs", "source");
    let lock = Row::new(WT, LOCK, "lockbytes");
    let stat = Row::new(STAT, LOCK, "file");
    let mut failed = Vec::new();
    for (label, recorded, ended, rows, hash, written, expected) in [
        ("same bytes and mode", LOCK, 5, vec![lock.clone(), source.clone()], "lockbytes", Some((4, 0o644)), Ok(vec![source.clone()])),
        ("other bytes", LOCK, 5, vec![source.clone(), Row::new(WT, LOCK, "otherbytes")], "otherbytes", Some((4, 0o644)), Err(LOCK.to_owned())),
        ("other mode", LOCK, 5, vec![lock.clone(), source.clone()], "lockbytes", Some((4, 0o600)), Err(LOCK.to_owned())),
        ("ended after the start", LOCK, 12, vec![lock.clone(), source.clone()], "lockbytes", Some((11, 0o644)), Ok(vec![source.clone()])),
        ("written after the call ended", LOCK, 5, vec![lock.clone(), source.clone()], "lockbytes", Some((14, 0o644)), Ok(vec![lock.clone(), source.clone()])),
        ("absent now", LOCK, 5, vec![lock.clone(), source.clone()], cjin_rows::ABSENT, None, Ok(vec![lock.clone(), source.clone()])),
        ("no record", "other/Cargo.lock", 5, vec![lock.clone()], "lockbytes", Some((4, 0o644)), Ok(vec![lock.clone()])),
        ("looked at, same bytes and mode", LOCK, 5, vec![stat.clone()], "lockbytes", Some((4, 0o644)), Ok(vec![])),
        ("looked at, other bytes now", LOCK, 5, vec![stat.clone()], "otherbytes", Some((4, 0o644)), Err(LOCK.to_owned())),
    ] {
        let locks = [(recorded.to_owned(), OwnWrite { hash: "lockbytes".into(), mode: 0o644, ended: at(ended) })].into();
        let current = written.map(|(changed, mode)| Written { changed: at(changed), identity: (1, 7), size: 9, mode });
        let actual = split(&rows, &locks, &|_| (hash.to_owned(), current));
        if actual != expected { failed.push(format!("{label}: {actual:?}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

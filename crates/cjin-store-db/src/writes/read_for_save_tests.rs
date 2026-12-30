// codechi:test zit
use crate::open_store;
use ccsrv_db::{DbError, OpenMode};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, Held, Inventories, Unusable};
use std::cell::Cell;
use std::time::{Duration, Instant};

#[test]
fn read_for_save_bounds_a_retried_save_by_its_own_window() {
    let hour = Duration::from_secs(3600);
    let cases: &[(&str, Duration, bool, Option<Duration>, Option<&str>)] = &[
        ("a first pass under a zero bound reads", Duration::ZERO, false, None, None),
        ("a first pass after the reads' budget is spent reads", hour, true, None, None),
        ("a retry inside the save's window reads", Deadline::DEFAULT, false, Some(Duration::ZERO), None),
        ("a retry after the reads' budget is spent reads", hour, true, Some(Duration::ZERO), None),
        ("a retry past the save's window ends unusable", Deadline::DEFAULT, false, Some(Duration::from_secs(61)),
            Some("save_runs: a save ran past its 60 s bound")),
    ];
    let mut failed = Vec::new();
    for &(label, limit, spent, begun_ago, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let deadline = Deadline::new(limit);
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_deadline(deadline.clone());
        if spent {
            let start = Instant::now();
            deadline.spend(start, start + hour);
        }
        let again = begun_ago.map(|ago| Instant::now().checked_sub(ago).unwrap());
        let mut ran = false;
        let result = db.read_for_save("save_runs", again, |_| { ran = true; Ok(7) });
        let outcome = match (result, expected) {
            (Ok(7), None) if ran => Ok(()),
            (Err(DbError::Backend(error)), Some(reason)) if !ran
                && Unusable::of(&error).map(|u| u.reason).as_deref() == Some(reason)
                && db.marked() == Err(error.clone()) => Ok(()),
            (other, _) => Err(format!("{label}: ran {ran}, got {other:?}, marked {:?}", db.marked())),
        };
        failed.extend(outcome.err());
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn publish_counts_a_refused_pass_against_the_save_begun_before_it() {
    let cases: &[(&str, Duration, Option<&str>)] = &[
        ("a refused pass inside the window saves on the next", Duration::ZERO, None),
        ("a refused pass past the window ends unusable", Duration::from_secs(61),
            Some("save_inventory_needing: a save ran past its 60 s bound")),
    ];
    let mut failed = Vec::new();
    for &(label, begun_ago, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let other = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let begun = Instant::now().checked_sub(begun_ago).unwrap();
        let passes = Cell::new(0);
        let wanted = [Row::new(WT, "wanted", "h")];
        let result = db.publish("save_inventory_needing", begun, || wanted.to_vec(), |inputs| {
            passes.set(passes.get() + 1);
            if passes.get() == 1 {
                other.save_inventory_needing("other", "k", &[Row::new(WT, "moved", "h")], &[], &[], None, &[])?;
            }
            inputs.link("inventory", "source", "k", &wanted)
        }, |_, (), _| Ok(Some(())), |_, (), _| Ok(Held::default()));
        let outcome = match (&result, expected) {
            (Ok(()), None) if passes.get() == 2 => Ok(()),
            (Err(error), Some(reason)) if passes.get() == 1
                && Unusable::of(error).map(|u| u.reason).as_deref() == Some(reason) => Ok(()),
            _ => Err(format!("{label}: {} passes, got {result:?}", passes.get())),
        };
        failed.extend(outcome.err());
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

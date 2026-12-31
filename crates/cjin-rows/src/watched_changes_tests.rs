// codechi:test zut
use crate::WatchedChanges;
use std::collections::BTreeSet;

#[test]
fn watched_changes_default_is_empty_and_not_lost() {
    assert_eq!(
        WatchedChanges::default(),
        WatchedChanges { written: BTreeSet::new(), named: BTreeSet::new(), lost: false, late: false, mark_error: None }
    );
}

#[test]
fn watched_changes_carries_late_apart_from_lost() {
    let late = WatchedChanges { late: true, ..Default::default() };
    let lost = WatchedChanges { lost: true, ..Default::default() };
    let both = WatchedChanges { lost: true, late: true, ..Default::default() };

    assert_ne!(late, lost);
    assert_ne!(late, both);
    assert_ne!(lost, both);
    assert_eq!(late.clone(), late);
    assert_eq!((late.lost, late.late), (false, true));
    assert_eq!((lost.lost, lost.late), (true, false));
    assert_eq!((both.lost, both.late), (true, true));
}

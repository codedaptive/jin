// codechi:test zut
use crate::WatchedChanges;
use std::collections::BTreeSet;

#[test]
fn watched_changes_default_is_empty_and_not_lost() {
    assert_eq!(
        WatchedChanges::default(),
        WatchedChanges { written: BTreeSet::new(), named: BTreeSet::new(), lost: false }
    );
}

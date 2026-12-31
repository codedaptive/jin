// codechi:test zut
use super::{feedback_id, finding_owner, StorageRow};
use crate::support::predicates::values;

#[test]
fn a_test_takes_precedence_over_verified_feedback() {
    let id = feedback_id("slow", "\na\nb");
    for (test, kind, files, owner) in [
        ("case", "slow", "\na\nb", "case"),
        ("", "slow", "\na\nb", "a"),
        ("", "other", "\na\nb", "the store's findings"),
        ("", "slow", "\na\nc", "the store's findings"),
    ] {
        let row = values(&[("test", test), ("id", &id), ("kind", kind), ("files", files)], &[]);
        assert_eq!(finding_owner(&StorageRow::new(row)), owner, "{test:?} {kind} {files:?}");
    }
}

// codechi:test zut
use super::standing;
use crate::reads::doomed_receipts::tests::DoomedHolds;
use ccsrv_db::persistence_kit::{Column, StoragePredicate::{And, In, IsTrue, Not}, TypedValue::Text};

#[test]
fn only_readable_doomed_ids_are_excluded() {
    let mut unread = Vec::new();
    let predicate = standing(&DoomedHolds, "receipts", "id", IsTrue, &mut unread).unwrap();
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread, cjin_store::Unread {
        kind: cjin_store::UnreadKind::Hold, name: "doomed  receipt".into(), reason: "its id cannot be read".into(),
    });
    let And(terms) = predicate else { panic!("{predicate:?}") };
    let [IsTrue, Not(excluded)] = terms.as_slice() else { panic!("{terms:?}") };
    let In(column, ids) = excluded.as_ref() else { panic!("{excluded:?}") };
    assert_eq!(*column, Column::new("receipts", "id"));
    assert_eq!(ids.as_slice(), &[Text("r1".into())]);
}

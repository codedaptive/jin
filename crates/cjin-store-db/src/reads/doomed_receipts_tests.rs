// codechi:test zut
use super::doomed_receipts;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Text};
use cjin_store::{Unread, UnreadKind};
use std::collections::BTreeSet;

pub(crate) struct DoomedHolds;

impl RowStore for DoomedHolds {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "holds");
        Ok([Text("r1".into()), Blob(vec![255])].into_iter().map(|id| StorageRow::from_pairs([
            ("holder", Text("doomed".into())), ("name", Text("".into())), ("what", Text("receipt".into())), ("id", id),
        ])).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn damaged_ids_are_reported_instead_of_deferred() {
    let (ids, unread) = doomed_receipts(&DoomedHolds).unwrap();
    assert_eq!(ids, BTreeSet::from(["r1".to_owned()]));
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].key, vec![
        Some(Text("holds".into())), Some(Text("doomed".into())), Some(Text("".into())),
        Some(Text("receipt".into())), Some(Blob(vec![255])),
    ]);
    assert_eq!(unread[0].unread, Unread {
        kind: UnreadKind::Hold, name: "doomed  receipt".into(), reason: "its id cannot be read".into(),
    });
}

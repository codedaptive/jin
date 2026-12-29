// codechi:test zut
use super::{settle, Holder, RowStore, StorageRow};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowKey, StoragePredicate, StorageResult, TypedValue::{self, Blob, Text},
};
use std::sync::Mutex;

#[derive(Default)]
struct Written {
    deletes: usize,
    inserted: Vec<Values>,
}

struct Holds(TypedValue, Mutex<Written>);

impl RowStore for Holds {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "holds");
        if self.1.lock().unwrap().deletes > 0 {
            return Ok(vec![]);
        }
        let mut row = values(&[("holder", "folder"), ("name", "/w"), ("what", "settled")], &[("serial", 1)]);
        row.insert("id".into(), self.0.clone());
        Ok(vec![StorageRow::new(row)])
    }

    fn insert(&self, table: &str, row: Values) -> StorageResult<RowHandle> {
        self.1.lock().unwrap().inserted.push(row);
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        self.1.lock().unwrap().deletes += 1;
        Ok(1)
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn an_unreadable_order_is_named_and_replaced() {
    let holder = Holder { folder: "/w".into(), commit: None, results: vec![], receipts: vec![], listings: vec![] };
    let named = "a hold Jin cannot read (its order cannot be read); it holds nothing";
    for (label, id, lines, replaced) in [
        ("a blob", Blob(b"[8,1,1]".to_vec()), vec![named], true),
        ("text that is not JSON", Text("soon".into()), vec![named], true),
        ("a later order", Text("[8,1,1]".into()), vec![], false),
        ("an earlier order", Text("[6,9,9]".into()), vec![], true),
    ] {
        let store = Holds(id, Mutex::default());
        let mut unread = vec![];
        settle(&store, &holder, (7, 1, 2), &mut unread).unwrap();
        assert_eq!(unread.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>(), lines, "{label}");
        let written = store.1.into_inner().unwrap();
        assert_eq!(written.deletes, usize::from(replaced), "{label}");
        let settled = values(
            &[("holder", "folder"), ("name", "/w"), ("what", "settled"), ("id", "[7,1,2]")], &[("serial", 1)],
        );
        assert_eq!(written.inserted, if replaced { vec![settled] } else { vec![] }, "{label}");
    }
}

// codechi:test zut
use super::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_store::{Unread, UnreadKind};
use std::collections::BTreeSet;

struct Holds(Values);

impl RowStore for Holds {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "holds");
        Ok(vec![StorageRow::new(self.0.clone())])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn matched_holds_need_readable_ids() {
    let holders = LiveHolders {
        folders: BTreeSet::from(["alice".into()]),
        commits: BTreeSet::from(["alice".into()]),
        calls: BTreeSet::from(["alice".into()]),
    };
    let mut failures = Vec::new();
    for holder in ["folder", "commit", "call"] {
        for (id, expected_live, unread_count) in [
            (TypedValue::Text("result-1".into()), vec!["result-1"], 0),
            (TypedValue::Blob(vec![1, 2]), vec![], 1),
            (TypedValue::Int(7), vec![], 1),
            (TypedValue::Null, vec![], 1),
        ] {
            let mut row = values(&[("holder", holder), ("name", "alice"), ("what", "result")], &[]);
            row.insert("id".into(), id.clone());
            let mut unread = Vec::new();
            let live = live_held(&Holds(row), "result", &["result-1"], &holders, &mut unread).unwrap();
            let actual_live: Vec<&str> = live.iter().map(String::as_str).collect();
            if actual_live != expected_live {
                failures.push(format!("{holder} {id:?}: live {actual_live:?}, expected {expected_live:?}"));
            }
            let expected_unread = (0..unread_count).map(|_| (
                vec![Some(TypedValue::Text("holds".into())), Some(TypedValue::Text(holder.into())),
                    Some(TypedValue::Text("alice".into())), Some(TypedValue::Text("result".into())), Some(id.clone())],
                Unread { kind: UnreadKind::Hold, name: format!("{holder} alice result"), reason: "its id cannot be read".into() },
            )).collect::<Vec<_>>();
            let actual_unread: Vec<_> = unread.into_iter().map(|item| (item.key, item.unread)).collect();
            if actual_unread != expected_unread {
                failures.push(format!("{holder} {id:?}: unread {actual_unread:?}, expected {expected_unread:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

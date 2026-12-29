// codechi:test zut
use super::{sweep_orphans, sweep_receipt_env, unread_link, StorageRow};
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, TypedValue};
use ccsrv_db::persistence_kit::TypedValue::{Null, Text};
use cjin_store::{Unread, UnreadKind};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

type Values = BTreeMap<String, TypedValue>;

#[derive(Default)]
struct DamagedSets {
    deleted: AtomicUsize,
    env_scans: AtomicUsize,
    env_owners: usize,
    asked: Mutex<Vec<usize>>,
    swept: Mutex<Vec<TypedValue>>,
}

impl RowStore for DamagedSets {
    fn query_projected(
        &self, table: &str, columns: &[&str], which: Option<&StoragePredicate>, _: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        match table {
            "receipt_caller_env" => {
                assert_eq!(columns, ["receipt", "name"]);
                self.env_scans.fetch_add(1, Ordering::Relaxed);
                Ok((0..self.env_owners).flat_map(|i| ["A", "B"].map(|name| StorageRow::from_pairs([
                    ("receipt", Text(format!("r{i:04}"))),
                    ("name", Text(name.into())),
                ]))).collect())
            }
            "receipts" => {
                assert_eq!(columns, ["id"]);
                let Some(StoragePredicate::In(_, ids)) = which else { panic!("receipts are asked by id") };
                self.asked.lock().unwrap().push(ids.len());
                let absent = [Text("r0000".into()), Text(format!("r{CHUNK:04}"))];
                Ok(ids.iter().filter(|id| !absent.contains(id))
                    .map(|id| StorageRow::from_pairs([("id", id.clone())])).collect())
            }
            "input_sets" => {
                let start = self.deleted.load(Ordering::Relaxed) + offset.unwrap_or(0);
                let end = (start + limit.unwrap_or(CHUNK + 1)).min(CHUNK + 1);
                Ok((start..end).map(|i| StorageRow::from_pairs([
                    ("digest", TypedValue::Blob(i.to_be_bytes().to_vec())),
                    ("members", Text("[]".into())),
                ])).collect())
            }
            "input_links" => Ok(Vec::new()),
            _ => panic!("unexpected table {table}"),
        }
    }

    fn delete(&self, table: &str, which: &StoragePredicate) -> StorageResult<usize> {
        if table == "receipt_caller_env" {
            let StoragePredicate::And(parts) = which else { panic!("env rows go by owner") };
            let [StoragePredicate::Eq(_, owner)] = parts.as_slice() else { panic!("env rows go by owner alone") };
            self.swept.lock().unwrap().push(owner.clone());
            return Ok(2);
        }
        assert_eq!(table, "input_sets");
        self.deleted.fetch_add(1, Ordering::Relaxed);
        Ok(1)
    }

    fn query(&self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>) -> StorageResult<Vec<StorageRow>> { unreachable!() }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn sweep_orphans_continues_after_a_full_page_of_unreadable_digests() {
    let store = DamagedSets::default();
    let mut unread = Vec::new();
    let cursor = sweep_orphans(&store, &[], &mut unread).unwrap().unwrap();
    assert_eq!(store.deleted.load(Ordering::Relaxed), CHUNK);
    assert!(!cursor.is_empty(), "a full page must not restart the walk");
    assert_eq!(store.env_scans.load(Ordering::Relaxed), 1);
    sweep_orphans(&store, &cursor, &mut unread).unwrap();
    assert_eq!(store.env_scans.load(Ordering::Relaxed), 1);
    assert_eq!(store.deleted.load(Ordering::Relaxed), CHUNK + 1);
    assert_eq!(unread.len(), CHUNK + 1);
}

#[test]
fn sweep_receipt_env_asks_owners_once_in_batches_and_removes_only_absent_ones() {
    let store = DamagedSets { env_owners: CHUNK + 1, ..DamagedSets::default() };
    let mut unread = Vec::new();
    sweep_receipt_env(&store, &mut unread).unwrap();
    assert_eq!(*store.asked.lock().unwrap(), [CHUNK, 1]);
    assert_eq!(*store.swept.lock().unwrap(), [Text("r0000".into()), Text("r0400".into())]);
    assert!(unread.is_empty());
}

#[test]
fn unread_link_names_the_readable_owner_and_keys_by_the_link() {
    for (scope, owner, name) in [
        (Text("test".into()), Text("owner".into()), "owner"),
        (Text("group".into()), Text("cargo:startup".into()), "the startup inputs of cargo"),
        (Null, Text("owner".into()), "the store's input sets"),
        (Text("test".into()), Null, "the store's input sets"),
    ] {
        let row = StorageRow::from_pairs([("scope", scope.clone()), ("owner", owner.clone()), ("key", Null)]);
        let met = unread_link(&row, "it has no key");
        let key = ["inputs", "input_links"].map(|part| Some(Text(part.into())));
        let key: Vec<_> = key.into_iter().chain([Some(scope), Some(owner), Some(Null)]).collect();
        assert_eq!(met.key, key, "{row:?}");
        assert_eq!(met.unread, Unread {
            kind: UnreadKind::InputRecord, name: name.into(), reason: "it has no key".into(),
        }, "{row:?}");
    }
}

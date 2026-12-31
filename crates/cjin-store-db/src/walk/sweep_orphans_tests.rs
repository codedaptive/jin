// codechi:test zut
use super::{sweep_orphans, unread_link, StorageRow};
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, TypedValue};
use ccsrv_db::persistence_kit::TypedValue::{Null, Text};
use cjin_store::{Unread, UnreadKind};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

type Values = BTreeMap<String, TypedValue>;

#[derive(Default)]
pub(super) struct DamagedSets {
    pub(super) deleted: AtomicUsize,
    pub(super) env_scans: AtomicUsize,
    pub(super) env_owners: usize,
    pub(super) asked: Mutex<Vec<usize>>,
    pub(super) swept: Mutex<Vec<(TypedValue, TypedValue)>>,
    pub(super) mixed: bool,
    pub(super) zero_delete: bool,
}

impl RowStore for DamagedSets {
    fn query_projected(
        &self, table: &str, columns: &[&str], which: Option<&StoragePredicate>, _: &[OrderClause],
        limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        match table {
            "receipt_caller_env" => {
                assert_eq!(columns, ["receipt", "name"]);
                assert!(which.is_none());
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
                let deleted = self.deleted.load(Ordering::Relaxed);
                let rows = (0..CHUNK + 1).filter_map(|i| {
                    let digest = if self.mixed && i < CHUNK {
                        Text(format!("d{i:04}"))
                    } else {
                        if i - if self.mixed { CHUNK } else { 0 } < deleted { return None }
                        TypedValue::Blob(i.to_be_bytes().to_vec())
                    };
                    let selected = match (which, &digest) {
                        (None, _) => true,
                        (Some(StoragePredicate::Gt(_, Text(bound))), Text(value)) => value > bound,
                        (Some(StoragePredicate::Gt(_, Text(_))), TypedValue::Blob(_)) => true,
                        _ => panic!("unexpected input_sets predicate {which:?}"),
                    };
                    selected.then(|| StorageRow::from_pairs([
                        ("digest", digest), ("members", Text("[]".into())),
                    ]))
                });
                Ok(rows.skip(offset.unwrap_or(0)).take(limit.unwrap_or(CHUNK + 1)).collect())
            }
            "input_links" => {
                let digests = match which {
                    Some(StoragePredicate::Or(parts)) => match &parts[0] {
                        StoragePredicate::In(_, digests) => digests.clone(),
                        _ => panic!("links are selected by digest"),
                    },
                    Some(StoragePredicate::Eq(_, digest)) => vec![digest.clone()],
                    _ => panic!("links are selected by digest"),
                };
                Ok(digests.into_iter().map(|digest| StorageRow::from_pairs([
                    ("digest", digest.clone()), ("scope", Text("test".into())),
                    ("owner", Text("owner".into())), ("key", digest),
                ])).collect())
            },
            _ => panic!("unexpected table {table}"),
        }
    }

    fn delete(&self, table: &str, which: &StoragePredicate) -> StorageResult<usize> {
        if table == "receipt_caller_env" {
            let StoragePredicate::And(parts) = which else { panic!("env rows go by key") };
            let values: Vec<_> = parts.iter().map(|part| match part {
                StoragePredicate::Eq(_, value) => value,
                _ => panic!("env rows go by key"),
            }).collect();
            let mut swept = self.swept.lock().unwrap();
            let before = swept.len();
            for i in 0..self.env_owners {
                for name in ["A", "B"] {
                    let owner = Text(format!("r{i:04}"));
                    let name = Text(name.into());
                    if values.iter().all(|value| **value == owner || **value == name)
                        && !swept.contains(&(owner.clone(), name.clone())) {
                        swept.push((owner, name));
                    }
                }
            }
            return Ok(swept.len() - before);
        }
        assert_eq!(table, "input_sets");
        let StoragePredicate::And(parts) = which else { panic!("sets are deleted by their cells") };
        assert!(parts.iter().any(|part| matches!(part, StoragePredicate::Eq(_, TypedValue::Blob(_)))));
        if self.zero_delete { return Ok(0) }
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
fn sweep_orphans_continues_after_a_full_page_of_readable_digests() {
    let store = DamagedSets { mixed: true, ..DamagedSets::default() };
    let mut unread = Vec::new();
    let cursor = sweep_orphans(&store, &[], &mut unread).unwrap().unwrap();
    assert_eq!(cursor, ["d0399"]);
    assert_eq!(store.deleted.load(Ordering::Relaxed), 0);
    assert_eq!(store.env_scans.load(Ordering::Relaxed), 1);
    let next = sweep_orphans(&store, &cursor, &mut unread).unwrap().unwrap();
    assert_eq!(next, ["links", "0"]);
    assert_eq!(store.env_scans.load(Ordering::Relaxed), 1);
    assert_eq!(store.deleted.load(Ordering::Relaxed), 1);
    let removed: Vec<_> = unread.iter().filter(|met| met.unread.reason == "its digest cannot be read").collect();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].key, [
        Some(Text("inputs".into())),
        Some(Text("input_sets".into())),
        Some(TypedValue::Blob(CHUNK.to_be_bytes().to_vec())),
    ]);
    assert_eq!(removed[0].unread, Unread {
        kind: UnreadKind::InputRecord,
        name: "the store's input sets".into(),
        reason: "its digest cannot be read".into(),
    });
}

#[test]
fn sweep_orphans_does_not_repeat_a_page_when_deletes_remove_nothing() {
    let store = DamagedSets { zero_delete: true, ..DamagedSets::default() };
    let mut unread = Vec::new();
    let cursor = sweep_orphans(&store, &[], &mut unread).unwrap();
    assert_eq!(cursor, Some(vec!["links".into(), "0".into()]));
    assert_eq!(store.deleted.load(Ordering::Relaxed), 0);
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

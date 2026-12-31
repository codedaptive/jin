// codechi:test zut
use super::damaged_set_holders;
use crate::support::chunk::CHUNK;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::program_hash;
use std::collections::BTreeSet;

struct Sets(Vec<(&'static str, Values)>);

fn rank(value: &TypedValue) -> (u8, &[u8]) {
    match value {
        TypedValue::Int(_) => (0, &[]),
        TypedValue::Text(text) => (1, text.as_bytes()),
        TypedValue::Blob(bytes) => (2, bytes),
        other => panic!("unexpected value: {other:?}"),
    }
}

fn matches(row: &Values, which: &StoragePredicate) -> bool {
    match which {
        StoragePredicate::And(all) => all.iter().all(|one| matches(row, one)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        StoragePredicate::In(column, among) => row.get(&column.name).is_some_and(|value| among.contains(value)),
        StoragePredicate::Gt(column, bound) => row.get(&column.name).is_some_and(|value| rank(value) > rank(bound)),
        StoragePredicate::Gte(column, bound) => row.get(&column.name).is_some_and(|value| rank(value) >= rank(bound)),
        StoragePredicate::Lt(column, bound) => row.get(&column.name).is_some_and(|value| rank(value) < rank(bound)),
        other => panic!("unexpected predicate: {other:?}"),
    }
}

impl RowStore for Sets {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let mut rows: Vec<_> = self.0.iter()
            .filter(|(name, row)| *name == table && which.is_none_or(|which| matches(row, which)))
            .map(|(_, row)| row)
            .collect();
        if !order.is_empty() {
            rows.sort_by_key(|row| rank(&row["digest"]));
        }
        Ok(rows.into_iter().take(limit.unwrap_or(usize::MAX)).map(|row| StorageRow::new(row.clone())).collect())
    }

    fn count(&self, table: &str, which: Option<&StoragePredicate>) -> StorageResult<usize> {
        Ok(self.query(table, which, &[], None, None)?.len())
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn set(digest: &str, members: &str) -> (&'static str, Values) {
    ("input_sets", values(&[("digest", digest), ("members", members)], &[]))
}

fn link(scope: &str, owner: &str, key: &str, digest: &str) -> (&'static str, Values) {
    ("input_links", values(&[("scope", scope), ("owner", owner), ("key", key), ("digest", digest)], &[]))
}

fn holders(expected: &[(&str, &str, &str)]) -> BTreeSet<(String, String, String)> {
    expected.iter().map(|&(scope, owner, key)| (scope.into(), owner.into(), key.into())).collect()
}

#[test]
fn only_existing_damaged_sets_give_their_holders_and_name_their_damaged_links() {
    let (healthy, malformed, missing) = (program_hash(b"[1]"), program_hash(b"[2]"), program_hash(b"[9]"));
    let mut unreadable_owner = link("test", "", "blob owner", &malformed);
    unreadable_owner.1.insert("owner".into(), TypedValue::Blob(vec![0xff]));
    let mut keyless = link("test", "k", "", &malformed);
    keyless.1.remove("key");
    let mut keyless_group = link("group", "kg", "", &malformed);
    keyless_group.1.remove("key");
    let registration = |test: &str, key: &str| ("registrations", values(&[("test", test), ("key", key)], &[]));
    let store = Sets(vec![
        registration("k", "first"),
        registration("k", "second"),
        ("input_rows", values(&[], &[("position", 1)])),
        set(&healthy, "[1]"),
        set(&malformed, "not json"),
        set("another digest", "[1]"),
        set(&missing, "[9]"),
        link("test", "t", "healthy", &healthy),
        link("test", "a", "malformed", &malformed),
        link("group", "g", "mismatch", "another digest"),
        link("test", "t", "missing", &missing),
        link("test", "t", "orphan", "no such set"),
        link("unit", "u", "other scope", &malformed),
        unreadable_owner,
        keyless,
        keyless_group,
    ]);
    let (held, unread) = damaged_set_holders(&store).unwrap();
    assert_eq!(held, holders(&[
        ("test", "a", "malformed"), ("group", "g", "mismatch"), ("test", "t", "missing"),
        ("test", "k", "first"), ("test", "k", "second"),
    ]));
    let named: BTreeSet<_> = unread.into_iter().map(|unmet| (unmet.unread.name, unmet.unread.reason)).collect();
    let expected = [("the store's input links", "its owner cannot be read"), ("k", "it has no key"), ("kg", "it has no key")];
    assert_eq!(named, expected.map(|(name, reason)| (name.to_string(), reason.to_string())).into());
}

#[test]
fn damaged_sets_on_later_pages_give_their_holders() {
    let digest = |n: usize| format!("{n:06}");
    let mut rows: Vec<_> = (0..CHUNK * 2).rev().map(|n| set(&digest(n), "not json")).collect();
    rows.extend([
        link("test", "t", "first page", &digest(CHUNK - 1)),
        link("test", "t", "second page", &digest(CHUNK)),
        link("test", "t", "last", &digest(CHUNK * 2 - 1)),
    ]);
    let (held, unread) = damaged_set_holders(&Sets(rows)).unwrap();
    assert_eq!(held, holders(&[
        ("test", "t", "first page"), ("test", "t", "second page"), ("test", "t", "last"),
    ]));
    assert!(unread.is_empty());
}

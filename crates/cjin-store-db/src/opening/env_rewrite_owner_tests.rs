// codechi:test zut
use super::env_rewrite_owner;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};

const COLLECTIVE: &str = "the store's environment values";

struct Records(Vec<(&'static str, Values)>);

fn text<'a>(row: &'a Values, column: &str) -> &'a str {
    match row.get(column) {
        Some(TypedValue::Text(value)) => value,
        _ => "",
    }
}

fn matches(row: &Values, which: &StoragePredicate) -> bool {
    match which {
        StoragePredicate::And(all) => all.iter().all(|one| matches(row, one)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        StoragePredicate::In(column, among) => row.get(&column.name).is_some_and(|value| among.contains(value)),
        StoragePredicate::Gt(column, TypedValue::Text(bound)) => text(row, &column.name) > bound.as_str(),
        StoragePredicate::Lt(column, TypedValue::Blob(_)) => {
            matches!(row.get(&column.name), Some(TypedValue::Text(_) | TypedValue::Int(_)))
        }
        _ => unreachable!(),
    }
}

impl RowStore for Records {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "refused" || self.0.iter().any(|(name, _)| *name == "refused") {
            return Err(StorageError::BackendError { underlying: "query refused".into() });
        }
        let which = which.expect("an owner lookup requires a predicate");
        let mut found: Vec<_> = self.0.iter().filter(|(name, row)| *name == table && matches(row, which))
            .map(|(_, row)| row).collect();
        if !order.is_empty() {
            found.sort_by_key(|row| text(row, "test"));
        }
        found.truncate(limit.unwrap_or(usize::MAX));
        Ok(found.into_iter().map(|row| StorageRow::new(row.clone())).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn named(store: &Records, table: &str, row: Values) -> String {
    env_rewrite_owner(store, table, &StorageRow::new(row)).unwrap()
}

#[test]
fn a_row_with_an_owner_column_is_named_under_it() {
    for (table, column, owner, expected) in [
        ("groups", "name", "build:cargo:src", "the cargo build inputs of src"),
        ("inventory_rows", "source", "cargo:root", "the cargo listing of root"),
        ("registration_rows", "test", "a-test", "a-test"),
        ("paths", "test", "a-test", "a-test"),
        ("receipt_caller_env", "receipt", "a-receipt", "a-receipt"),
        ("crate_builds", "unit", "a-unit", "a-unit"),
    ] {
        assert_eq!(named(&Records(vec![]), table, values(&[(column, owner)], &[])), expected, "{table}");
        assert_eq!(named(&Records(vec![]), table, values(&[], &[])), COLLECTIVE, "{table} without {column}");
    }
    assert_eq!(named(&Records(vec![]), "input_blocks", values(&[], &[("id", 77)])), "input block 77");
}

#[test]
fn an_input_row_is_named_under_the_first_owner_its_links_reach() {
    let member = |digest, position| ("input_members", values(&[("digest", digest)], &[("position", position)]));
    let link = |digest, scope, owner| {
        ("input_links", values(&[("digest", digest), ("scope", scope), ("owner", owner), ("key", "k")], &[]))
    };
    let store = Records(vec![
        member("one", 7), member("two", 7), member("other", 8), member("unheld", 9),
        link("one", "group", "a"), link("two", "test", "z"), link("two", "test", "m"), link("other", "test", "b"),
    ]);
    for (position, expected) in [(7, "m"), (8, "b"), (9, COLLECTIVE), (10, COLLECTIVE)] {
        assert_eq!(named(&store, "input_rows", values(&[], &[("position", position)])), expected, "{position}");
    }
    assert_eq!(named(&store, "input_rows", values(&[("position", "7")], &[])), COLLECTIVE);
}

#[test]
fn a_row_hash_is_named_under_the_first_test_whose_path_holds_it() {
    let path = |hash, test| ("paths", values(&[("kind", "env"), ("name", "V"), ("hash", hash), ("test", test)], &[]));
    let store = Records(vec![
        path("abc", "t-b"), path("abc", ""), path("abc", "t-a"), path("def", "a"), path("ghi", "build:cargo:src"),
    ]);
    let row = |hash| values(&[("kind", "env"), ("name", "V"), ("hash", hash)], &[]);
    assert_eq!(named(&store, "row_hashes", row("abc")), "t-a");
    assert_eq!(named(&store, "row_hashes", row("ghi")), "build:cargo:src");
    assert_eq!(named(&store, "row_hashes", row("none")), COLLECTIVE);
    assert_eq!(named(&store, "row_hashes", values(&[("kind", "env"), ("name", "V")], &[])), COLLECTIVE);
}

#[test]
fn a_refused_lookup_is_the_backend_error() {
    let store = Records(vec![("refused", values(&[], &[]))]);
    for (table, row) in [
        ("input_rows", values(&[], &[("position", 7)])),
        ("row_hashes", values(&[("kind", "env"), ("name", "V"), ("hash", "abc")], &[])),
    ] {
        let error = env_rewrite_owner(&store, table, &StorageRow::new(row)).unwrap_err();
        assert!(format!("{error:?}").contains("query refused"), "{table}: {error:?}");
    }
}

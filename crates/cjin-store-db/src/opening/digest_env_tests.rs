// codechi:test zut
use super::{rewrite_blocks, rewrite_values, settled, RowStore, StorageRow};
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowKey, StoragePredicate, StorageResult, TypedValue::{self, Blob, Text},
};
use std::sync::Mutex;

#[derive(Default)]
struct Written {
    deletes: usize,
    upserted: Vec<Values>,
}

struct Holds(&'static str, TypedValue, Mutex<Written>);

impl RowStore for Holds {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let name = ("name".to_string(), Text("VARIABLE".into()));
        Ok(vec![StorageRow::new(Values::from([name, (self.0.to_string(), self.1.clone())]))])
    }

    fn upsert(&self, table: &str, row: Values, _: &[String]) -> StorageResult<RowHandle> {
        self.2.lock().unwrap().upserted.push(row);
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        self.2.lock().unwrap().deletes += 1;
        Ok(1)
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

const UNREAD_VALUE: &str =
    "VARIABLE: a stored record cannot be read (its value cannot be read); it is left as it is.";

#[test]
fn an_unreadable_value_stays_as_read_and_is_named() {
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let name = ("name".to_string(), Text("VARIABLE".into()));
    let digested = Values::from([name.clone(), ("hash".to_string(), Text(digest.into()))]);
    let blob = Values::from([name, ("hash".to_string(), Blob(b"abc".to_vec()))]);
    for (label, value, key, upserted, deletes, lines) in [
        ("a blob outside the key", Blob(b"abc".to_vec()), &["position"][..], vec![], 0, vec![UNREAD_VALUE]),
        ("a blob in the key", Blob(b"abc".to_vec()), &["kind", "name", "hash"][..], vec![blob], 1, vec![UNREAD_VALUE]),
        ("text", Text("abc".into()), &["position"][..], vec![digested], 0, vec![]),
    ] {
        let store = Holds("hash", value, Mutex::default());
        let mut unmet = vec![];
        rewrite_values(&store, "input_rows", "hash", key, &mut unmet).unwrap();
        assert_eq!(unmet.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>(), lines, "{label}");
        let written = store.2.into_inner().unwrap();
        assert_eq!(written.upserted, upserted, "{label}");
        assert_eq!(written.deletes, deletes, "{label}");
    }
}

#[test]
fn an_unreadable_block_is_never_deleted_and_is_named() {
    for (label, table, column, key, value, line) in [
        (
            "rows that cannot be decoded", "input_blocks", "data", &["id"][..], Text("not rows".into()),
            "the store's input blocks: a stored record cannot be read (its rows cannot be decoded); it is left as it is.",
        ),
        (
            "a blob build record", "crate_builds", "reads", &["unit", "artifact"][..], Blob(vec![0]),
            "the store's build records: a stored record cannot be read (its rows cannot be read); it is left as it is.",
        ),
    ] {
        let store = Holds(column, value, Mutex::default());
        let mut unmet = vec![];
        rewrite_blocks(&store, table, column, key, &mut unmet).unwrap();
        assert_eq!(unmet.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>(), [line], "{label}");
        let written = store.2.into_inner().unwrap();
        assert_eq!(written.deletes, 0, "{label}");
        assert!(written.upserted.is_empty(), "{label}");
    }
}

#[test]
fn a_step_that_cannot_be_read_is_named_and_only_a_pending_vacuum_vacuums() {
    for (label, slot, vacuum, lines) in [
        (
            "a step that cannot be read", Some(Err("its step cannot be read".into())), false,
            vec!["the store's environment digest step: a stored record cannot be read (its step cannot be read); it is left as it is."],
        ),
        ("a pending vacuum", Some(Ok(1)), true, vec![]),
        ("no step", None, false, vec![]),
    ] {
        let (vacuums, unmet) = settled(slot);
        assert_eq!((vacuums, unmet.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>()), (vacuum, lines.into_iter().map(String::from).collect()), "{label}");
    }
}

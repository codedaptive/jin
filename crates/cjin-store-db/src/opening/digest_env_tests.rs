// codechi:test zut
use super::{rewrite_env_blocks, rewrite_values, settled, RowStore, StorageRow};
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowKey, StoragePredicate, StorageResult, TypedValue::{self, Blob, Int, Text},
};
use std::sync::Mutex;

#[derive(Default)]
struct Written {
    deletes: usize,
    upserted: Vec<Values>,
}

struct Holds(Values, Mutex<Written>);

fn holds(column: &str, value: TypedValue) -> Holds {
    let name = ("name".to_string(), Text("VARIABLE".into()));
    Holds(Values::from([name, (column.to_string(), value)]), Mutex::default())
}

impl RowStore for Holds {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(vec![StorageRow::new(self.0.clone())])
    }

    fn upsert(&self, table: &str, row: Values, _: &[String]) -> StorageResult<RowHandle> {
        self.1.lock().unwrap().upserted.push(row);
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        self.1.lock().unwrap().deletes += 1;
        Ok(1)
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

const UNREAD_VALUE: &str = "the store's environment values: a stored record cannot be read \
    (VARIABLE: its value cannot be read); it is left as it is.";

#[test]
fn a_normalized_rekeyed_row_is_named_by_the_key_it_is_written_under() {
    let row = Values::from([
        ("kind".to_string(), Text("env".into())),
        ("name".to_string(), Blob(vec![0xff])),
        ("hash".to_string(), Text("-".into())),
    ]);
    let store = Holds(row, Mutex::default());
    let mut unmet = vec![];
    rewrite_values(&store, "row_hashes", "hash", &["kind", "name", "hash"], &mut unmet).unwrap();
    let key = [
        Some(Text("stored".into())),
        Some(Text("row_hashes".into())),
        Some(Text("env".into())),
        Some(Blob(vec![0xff])),
        Some(Text("unset".into())),
    ];
    assert_eq!(unmet.len(), 1);
    assert_eq!(unmet[0].key, key);
    assert_eq!(
        unmet[0].unread.to_string(),
        "the store's environment values: a stored record cannot be read (its name cannot be read); \
         its absent value is normalized to unset.",
    );
    let written = store.1.into_inner().unwrap();
    assert_eq!(written.upserted[0].get("hash"), Some(&Text("unset".into())));
}

#[test]
fn an_unreadable_value_stays_as_read_and_is_named() {
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let name = ("name".to_string(), Text("VARIABLE".into()));
    let digested = Values::from([name.clone(), ("hash".to_string(), Text(digest.into()))]);
    let number = Values::from([name, ("hash".to_string(), Int(7))]);
    for (label, value, key, upserted, deletes, rewritten) in [
        ("a number outside the key", Int(7), &["position"][..], vec![], 0, false),
        ("a number in the key", Int(7), &["kind", "name", "hash"][..], vec![number], 1, false),
        ("text", Text("abc".into()), &["position"][..], vec![digested.clone()], 0, true),
        ("a blob", Blob(b"abc".to_vec()), &["position"][..], vec![digested], 0, true),
    ] {
        let store = holds("hash", value);
        let mut unmet = vec![];
        rewrite_values(&store, "input_rows", "hash", key, &mut unmet).unwrap();
        assert_eq!(unmet.len(), 1, "{label}");
        let notice = &unmet[0].unread;
        if rewritten {
            assert_eq!(notice.name, "the store's environment values", "{label}");
            assert_eq!(notice.kind, cjin_store::UnreadKind::EnvDigestRewritten { variable: "VARIABLE".into() }, "{label}");
        } else {
            assert_eq!(notice.to_string(), UNREAD_VALUE, "{label}");
        }
        let written = store.1.into_inner().unwrap();
        assert_eq!(written.upserted, upserted, "{label}");
        assert_eq!(written.deletes, deletes, "{label}");
    }
}

#[test]
fn a_null_or_missing_inventory_value_is_damage_not_unset() {
    for value in [None, Some(TypedValue::Null)] {
        let mut row = Values::from([("name".into(), Text("VARIABLE".into()))]);
        if let Some(cell) = value {
            row.insert("hash".into(), cell);
        }
        let store = Holds(row, Mutex::default());
        let mut unmet = vec![];
        rewrite_values(&store, "inventory_rows", "hash", &["source", "key", "kind", "name"], &mut unmet).unwrap();
        assert_eq!(unmet.len(), 1);
        assert_eq!(unmet[0].unread.name, "VARIABLE");
        assert_eq!(unmet[0].unread.reason, "it has no value");
        assert_eq!(unmet[0].unread.kind, cjin_store::UnreadKind::StoredRecord { meaning: "it is left as it is." });
        assert!(store.1.into_inner().unwrap().upserted.is_empty());
    }
}

#[test]
fn a_blob_sentinel_is_normalized_except_in_caller_env() {
    for (table, column, count) in [("input_rows", "hash", 1), ("receipt_caller_env", "value", 0)] {
        let (store, mut unmet) = (holds(column, Blob(b"-".to_vec())), vec![]);
        rewrite_values(&store, table, column, &["position"], &mut unmet).unwrap();
        let written = store.1.into_inner().unwrap();
        let unset = written.upserted.iter().filter(|row| row.get(column) == Some(&Text("unset".into()))).count();
        assert_eq!((unmet.len(), unset, written.upserted.len()), (count, count, count), "{table}");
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
        let store = holds(column, value);
        let mut unmet = vec![];
        rewrite_env_blocks(&store, table, column, key, &mut unmet).unwrap();
        assert_eq!(unmet.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>(), [line], "{label}");
        let written = store.1.into_inner().unwrap();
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

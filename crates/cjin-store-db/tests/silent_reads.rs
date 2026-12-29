use ccsrv_db::{
    persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{BuildReads, CallKind, CallStart, History, HeldTest, Inventories, Live, Observations, Prune, Receipt, Receipts, RegistrationIndex, SavedRun, UnreadKind, REPEATED_FAULT};
use cjin_store_db::{open_store, store_path};
use std::collections::BTreeMap;
use tempfile::TempDir;

type Values = BTreeMap<String, TypedValue>;

fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.into())
}

fn fixture() -> (TempDir, Db) {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let table = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|s| s.to_string()).collect())
    };
    let tables = vec![
        table("observations", vec![C::text("id"), C::text("test"), C::text("key"), C::text("outcome"), C::int("forgotten"), C::int("time"), C::text("caller"), C::int("versions"), C::text("build").nullable(), C::text("reason").nullable(), C::int("serial")], &["id"]),
        table("outputs", vec![C::text("id"), C::text("text"), C::int("serial")], &["id"]),
        table("holds", vec![C::text("holder"), C::text("name"), C::text("what"), C::text("id"), C::int("serial")], &["holder", "name", "what", "id"]),
        table("last_faults", vec![C::text("test"), C::text("message")], &["test"]),
        table("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], &["receipt", "name"]),
        table("findings", vec![C::text("id"), C::text("kind"), C::text("test"), C::text("files"), C::text("message"), C::int("time")], &["id"]),
        table("registrations", vec![C::text("test"), C::text("key"), C::int("duration_ms"), C::text("platform"), C::int("time")], &["test", "key"]),
        table("inventory", vec![C::text("source"), C::text("key"), C::text("tests"), C::int("time")], &["source", "key"]),
        table("test_programs", vec![C::text("test"), C::text("program")], &["test", "program"]),
        table("crate_builds", vec![C::text("unit"), C::text("artifact"), C::text("reads"), C::text("time").nullable()], &["unit", "artifact"]),
        table("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]),
        table("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], &["position"]),
        table("env_digest_pending", vec![C::int("slot")], &["slot"]),
    ];
    let db = Db::open(&store_path(dir.path(), "proof"), &SchemaDeclaration::new("ccjin", 21, tables), OpenMode::Write).unwrap();
    (dir, db)
}

fn row(table: &str) -> Values {
    let fields: &[(&str, TypedValue)] = match table {
        "observations" => &[("id", text("result")), ("test", text("test")), ("key", text("key")), ("outcome", text("pass")), ("forgotten", TypedValue::Int(0)), ("time", TypedValue::Int(10)), ("caller", text("caller")), ("versions", TypedValue::Int(0)), ("serial", TypedValue::Int(1))],
        "outputs" => &[("id", text("result")), ("text", text("output")), ("serial", TypedValue::Int(1))],
        "holds" => &[("holder", text("folder")), ("name", text("work")), ("what", text("result")), ("id", text("result")), ("serial", TypedValue::Int(1))],
        "last_faults" => &[("test", text("test")), ("message", text("fault"))],
        "receipt_caller_env" => &[("receipt", text("receipt")), ("name", text("ENV")), ("value", text("digest"))],
        "findings" => &[("id", text("finding")), ("kind", text("kind")), ("test", text("test")), ("files", text("[]")), ("message", text("message")), ("time", TypedValue::Int(10))],
        "registrations" => &[("test", text("test")), ("key", text("key")), ("duration_ms", TypedValue::Int(1)), ("platform", text("platform")), ("time", TypedValue::Int(10))],
        "inventory" => &[("source", text("source")), ("key", text("key")), ("tests", text("[]")), ("time", TypedValue::Int(10))],
        "test_programs" => &[("test", text("test")), ("program", text("program"))],
        "crate_builds" => &[("unit", text("unit")), ("artifact", text("artifact")), ("reads", text("[]")), ("time", text("2026-01-01T00:00:00Z"))],
        "build_writes" => &[("unit", text("unit")), ("files", text("[]"))],
        "input_rows" => &[("position", TypedValue::Int(1)), ("kind", text("file")), ("name", text("path")), ("hash", text("hash"))],
        _ => panic!("unknown fixture table: {table}"),
    };
    fields.iter().map(|(name, value)| ((*name).into(), value.clone())).collect()
}

fn plant_row(db: &Db, table: &str, values: Values) -> Result<(), ccsrv_db::DbError> {
    db.write(|store| store.insert(table, values).map(|_| ()).map_err(Db::kit))
}

fn plant(db: &Db, table: &str, column: &str, value: TypedValue) -> Result<(), ccsrv_db::DbError> {
    let mut values = row(table);
    values.insert(column.into(), value);
    plant_row(db, table, values)
}

fn run() -> SavedRun<'static> {
    SavedRun { test: "new-test", key: "new-key", rows: &[], duration_ms: 1, platform: "p", outcome: "pass", reason: None, output: "", caller: "caller", group: None }
}

fn proof(result: &str) -> Receipt {
    Receipt::new("repo".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "test".into(), result: result.into(), outcome: "pass".into() }], vec![]).unwrap()
}

fn named_once(store: &impl History, owner: &str) {
    let found: Vec<_> = store.unread_calls().into_iter().filter(|item| item.name.contains(owner)).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].reason.is_empty());
}

fn build_named_once(store: &impl History, owner: &str, meaning: &'static str) {
    let found: Vec<_> = store.unread_calls().into_iter().filter(|item| item.name == owner).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].reason.is_empty());
    assert_eq!(found[0].kind, UnreadKind::StoredRecord { meaning });
    assert_eq!(found[0].to_string(), format!("{owner}: a stored record cannot be read ({}); {meaning}", found[0].reason));
}

macro_rules! disputed_case {
    ($name:ident, $held:expr, $field:literal, $damage:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let mut held = row("observations");
            let mut other = row("observations");
            other.insert("id".into(), text("other"));
            other.insert("outcome".into(), text("fail"));
            other.insert("serial".into(), TypedValue::Int(2));
            if $held {
                held.insert($field.into(), $damage);
                other.insert("key".into(), text(""));
            } else {
                other.insert($field.into(), $damage);
            }
            plant_row(&raw, "observations", held).unwrap();
            plant_row(&raw, "observations", other).unwrap();
            let mut output = row("outputs");
            output.insert("id".into(), text("other"));
            output.insert("serial".into(), TypedValue::Int(if $field == "serial" { 0 } else { 2 }));
            plant_row(&raw, "outputs", output).unwrap();
            drop(raw);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let receipt = proof("result");
            assert_eq!(store.save_receipt(&receipt), Ok(receipt.id()));
            named_once(&store, "test");
        }
    };
}

disputed_case!(s5_d1_held_key, true, "key", TypedValue::Blob(vec![0xff]));
disputed_case!(s5_d2_outcome, false, "outcome", TypedValue::Blob(vec![0xff]));
disputed_case!(s5_d3_serial, false, "serial", text("not-an-integer"));
disputed_case!(s5_rework_disputed_test, false, "test", TypedValue::Blob(vec![0xff]));
disputed_case!(s5_rework_disputed_key, false, "key", TypedValue::Blob(vec![0xff]));

#[test]
fn s5_d5_update_faults() {
    let (dir, raw) = fixture();
    plant(&raw, "last_faults", "message", TypedValue::Blob(vec![0xff])).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_feedback(REPEATED_FAULT, &["test".into()], "repeated").unwrap();
    let faults = [("test".into(), "new fault".into())].into();
    assert!(store.update_faults(&[], &faults).unwrap().is_empty());
    assert!(store.findings().unwrap().iter().any(|(kind, message)| kind == REPEATED_FAULT && message == "repeated"));
    let rows = raw.read(|s| s.query("last_faults", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("message"), Some(&TypedValue::Blob(vec![0xff])));
    named_once(&store, "test");
}

#[test]
fn s5_rework_fault_with_unreadable_test_is_named_and_preserved() {
    let (dir, raw) = fixture();
    let damaged = TypedValue::Blob(vec![0xff]);
    plant(&raw, "last_faults", "test", damaged.clone()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.update_faults(&["test"], &Default::default()).unwrap();
    let rows = raw.read(|s| s.query("last_faults", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("test"), Some(&damaged));
    assert_eq!(rows[0].get("message"), Some(&text("fault")));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].reason, "its test cannot be read");
}

#[test]
fn s5_d6_config_digest_of_receipt() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    store.save_receipt(&receipt).unwrap();
    let mut values = row("receipt_caller_env");
    values.insert("receipt".into(), text(&receipt.id()));
    values.insert("name".into(), text("=config_digest"));
    values.insert("value".into(), TypedValue::Blob(vec![0xff]));
    plant_row(&raw, "receipt_caller_env", values).unwrap();
    assert_eq!(store.config_digest_of_receipt(&receipt.id()), Ok(None));
    named_once(&store, "repo");
}

macro_rules! caller_env_case {
    ($name:ident, $column:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let receipt = proof("absent");
            store.save_receipt(&receipt).unwrap();
            let mut values = row("receipt_caller_env");
            values.insert("receipt".into(), text(&receipt.id()));
            values.insert($column.into(), TypedValue::Blob(vec![0xff]));
            plant_row(&raw, "receipt_caller_env", values).unwrap();
            let mut readable = row("receipt_caller_env");
            readable.insert("receipt".into(), text(&receipt.id()));
            readable.insert("name".into(), text("GOOD"));
            plant_row(&raw, "receipt_caller_env", readable).unwrap();
            assert_eq!(store.receipt(&receipt.id()), Ok(None));
            assert_eq!(store.caller_env_of_receipt(&receipt.id()), Ok(None));
            assert_eq!(store.config_digest_of_receipt(&receipt.id()), Ok(None));
            named_once(&store, "repo zut code");
            let unread = store.unread_calls().into_iter().find(|item| item.name == "repo zut code").unwrap();
            assert_eq!(unread.kind, UnreadKind::Receipt);
            assert_eq!(unread.to_string(), format!("repo zut code: a receipt Jin cannot read ({}); it is missing", unread.reason));
        }
    };
}
caller_env_case!(s5_d7_caller_env_name, "name");
caller_env_case!(s5_d8_caller_env_value, "value");

#[test]
fn s5_rework_unreadable_hash_in_shared_env_input_rows_makes_each_test_missing() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let rows = [cjin_rows::Row::new(cjin_rows::ENV, "A", "digest"), cjin_rows::Row::new(cjin_rows::ENV, "B", "other")];
    let first = SavedRun { test: "first", rows: &rows, ..run() };
    let second = SavedRun { test: "second", rows: &rows, ..run() };
    let ids = store.save_runs(&[first, second]).unwrap();
    let which = StoragePredicate::Eq(Column::new("input_rows", "name"), text("A"));
    raw.write(|s| s.update("input_rows", [("hash".into(), TypedValue::Blob(vec![0xff]))].into(), &which).map(|_| ()).map_err(Db::kit)).unwrap();
    let registrations = store.registrations_of(&["first".into(), "second".into()]).unwrap();
    let observations = store.observations_of(&["first".into(), "second".into()]).unwrap();
    for (test, id) in ["first", "second"].into_iter().zip(ids) {
        assert!(!registrations.by_test.get(test).is_some_and(|keys| keys.contains_key("new-key")), "{test}");
        assert!(registrations.missing.get(test).is_some_and(|keys| keys.contains_key("new-key")), "{test}");
        let records = &observations[&(test.into(), "new-key".into())];
        assert!(records.iter().any(|record| matches!(record,
            cjin_store::Recorded::Damaged(damage) if damage.id == id && damage.reason == cjin_store::UNREADABLE_INPUTS
        )), "{test}: {records:?}");
    }
    let unread: Vec<_> = store.unread_calls().into_iter().filter(|item| item.kind == UnreadKind::InputRecord).collect();
    assert_eq!(unread, vec![cjin_store::Unread {
        kind: UnreadKind::InputRecord, name: "first".into(), reason: "its hash cannot be read".into(),
    }]);
}

#[test]
fn s5_rework_prune_removes_unlinked_unreadable_receipt_env() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    store.save_receipt(&receipt).unwrap();
    let mut env = row("receipt_caller_env");
    env.insert("receipt".into(), text(&receipt.id()));
    env.insert("value".into(), TypedValue::Blob(vec![0xff]));
    plant_row(&raw, "receipt_caller_env", env).unwrap();
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    let rows = raw.read(|s| s.query("receipt_caller_env", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert!(rows.is_empty(), "{rows:?}");
    assert_eq!(store.receipt(&receipt.id()), Ok(None));
}

#[test]
fn s5_rework_raw_receipt_env_is_digested_on_rewrite() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    store.save_receipt(&receipt).unwrap();
    let mut env = row("receipt_caller_env");
    env.insert("receipt".into(), text(&receipt.id()));
    env.insert("value".into(), text("abc"));
    plant_row(&raw, "receipt_caller_env", env).unwrap();
    plant_row(&raw, "env_digest_pending", [("slot".into(), TypedValue::Int(0))].into()).unwrap();
    drop(store);
    drop(raw);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let expected = [("ENV".into(), cjin_store::CallerEnvValue::Digest(
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
    ))].into();
    assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt.clone())));
    assert_eq!(store.caller_env_of_receipt(&receipt.id()), Ok(Some(expected)));
    assert!(store.unread_calls().is_empty());
}

#[test]
fn s5_d9_save_pending_after_readable_time() {
    let (dir, raw) = fixture();
    let mut readable = row("findings");
    readable.insert("time".into(), TypedValue::Int(8_000_000_000_000_000_000));
    plant_row(&raw, "findings", readable).unwrap();
    let mut damaged = row("findings");
    damaged.insert("id".into(), text("damaged"));
    damaged.insert("time".into(), TypedValue::Blob(vec![0xff]));
    plant_row(&raw, "findings", damaged).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_pending("new-test", "reason", &[]).unwrap();
    let rows = raw.read(|s| s.query("findings", None, &[], None, None).map_err(Db::kit)).unwrap();
    let saved = rows.iter().find(|r| r.get("test") == Some(&text("new-test"))).unwrap();
    assert_eq!(saved.get("time"), Some(&TypedValue::Int(8_000_000_000_000_000_001)));
    named_once(&store, "test");
}

#[test]
fn s5_d9_save_inventory_after_readable_time() {
    let (dir, raw) = fixture();
    let mut readable = row("inventory");
    readable.insert("time".into(), TypedValue::Int(8_000_000_000_000_000_000));
    plant_row(&raw, "inventory", readable).unwrap();
    let mut damaged = row("inventory");
    damaged.insert("key".into(), text("damaged"));
    damaged.insert("time".into(), TypedValue::Blob(vec![0xff]));
    plant_row(&raw, "inventory", damaged).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_inventory_needing("source", "new-key", &[], &[], &[], None).unwrap();
    let rows = raw.read(|s| s.query("inventory", None, &[], None, None).map_err(Db::kit)).unwrap();
    let saved = rows.iter().find(|r| r.get("key") == Some(&text("new-key"))).unwrap();
    assert_eq!(saved.get("time"), Some(&TypedValue::Int(8_000_000_000_000_000_001)));
    named_once(&store, "source");
}

#[test]
fn s5_rework_inventory_unreadable_source_is_named_and_preserved() {
    let (dir, raw) = fixture();
    let damaged = TypedValue::Blob(vec![0xff]);
    plant(&raw, "inventory", "source", damaged.clone()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_inventory_needing("source", "new-key", &[], &[], &[], None).unwrap();
    let rows = raw.read(|s| s.query("inventory", None, &[], None, None).map_err(Db::kit)).unwrap();
    let kept = rows.iter().find(|r| r.get("source") == Some(&damaged)).unwrap();
    assert_eq!(kept.get("key"), Some(&text("key")));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].reason, "its source cannot be read");
}

#[test]
fn s5_d10_programs() {
    let (dir, raw) = fixture();
    plant(&raw, "test_programs", "program", TypedValue::Blob(vec![0xff])).unwrap();
    drop(raw);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(store.programs("test").unwrap().is_empty());
    named_once(&store, "test");
}

macro_rules! build_read_case {
    ($name:ident, $value:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            plant(&raw, "crate_builds", "reads", $value).unwrap();
            drop(raw);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.build_reads("unit", "artifact"), Ok(None));
            assert_eq!(store.build_reads("unit", "artifact"), Ok(None));
            build_named_once(&store, "the build of unit", "it is missing, so it is built again.");
        }
    };
}
build_read_case!(s5_d11_build_reads_blob, TypedValue::Blob(vec![0xff]));
build_read_case!(s5_d11_build_reads_json, text("["));

macro_rules! build_time_case {
    ($name:ident, $value:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let damaged = $value;
            plant(&raw, "crate_builds", "time", damaged.clone()).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_build_reads("unit", "artifact", &[]).unwrap();
            let rows = raw.read(|s| s.query("crate_builds", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("time"), Some(&damaged));
            assert_eq!(rows[0].get("reads"), Some(&text("[]")));
            build_named_once(&store, "the build of unit", "it is missing, so it is built again.");
            store.save_build_reads("unit", "other-artifact", &[]).unwrap();
            assert_eq!(store.build_reads("unit", "other-artifact"), Ok(Some(vec![])));
        }
    };
}
build_time_case!(s5_d12_build_time_blob, TypedValue::Blob(vec![0xff]));
build_time_case!(s5_d12_build_time_null, TypedValue::Null);

macro_rules! save_build_read_damage {
    ($name:ident, $damage:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let damage = $damage;
            plant(&raw, "crate_builds", "reads", damage.clone()).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_build_reads("unit", "artifact", &[]).unwrap();
            let rows = raw.read(|s| s.query("crate_builds", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("reads"), Some(&damage));
            assert_eq!(rows[0].get("time"), Some(&text("2026-01-01T00:00:00Z")));
            build_named_once(&store, "the build of unit", "it is missing, so it is built again.");
        }
    };
}
save_build_read_damage!(s5_rework_save_build_reads_blob, TypedValue::Blob(vec![0xff]));
save_build_read_damage!(s5_rework_save_build_reads_json, text("["));

macro_rules! build_writes_case {
    ($name:ident, $value:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            plant(&raw, "build_writes", "files", $value).unwrap();
            drop(raw);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.build_writes("unit"), Ok(vec![]));
            assert_eq!(store.build_writes("unit"), Ok(vec![]));
            build_named_once(&store, "the build writes of unit", "it is missing, so its writes are traced again.");
        }
    };
}
build_writes_case!(s5_d13_build_writes_blob, TypedValue::Blob(vec![0xff]));
build_writes_case!(s5_d13_build_writes_json, text("["));

macro_rules! save_build_writes_damage {
    ($name:ident, $damage:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let damage = $damage;
            plant(&raw, "build_writes", "files", damage.clone()).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_build_writes("unit", &["new-file".into()]).unwrap();
            let rows = raw.read(|s| s.query("build_writes", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("files"), Some(&damage));
            build_named_once(&store, "the build writes of unit", "it is missing, so its writes are traced again.");
        }
    };
}
save_build_writes_damage!(s5_rework_save_build_writes_blob, TypedValue::Blob(vec![0xff]));
save_build_writes_damage!(s5_rework_save_build_writes_json, text("["));

macro_rules! serial_case {
    ($name:ident, $table:literal, $other:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            plant(&raw, $table, "serial", text("not-an-integer")).unwrap();
            let mut readable = row($table);
            readable.insert("id".into(), text("high-same-table"));
            readable.insert("serial".into(), TypedValue::Int(80));
            plant_row(&raw, $table, readable).unwrap();
            let mut highest = row($other);
            highest.insert("id".into(), text("high-other-table"));
            highest.insert("serial".into(), TypedValue::Int(90));
            plant_row(&raw, $other, highest).unwrap();
            if $table == "outputs" {
                let mut owner = row("observations");
                owner.insert("serial".into(), TypedValue::Int(50));
                plant_row(&raw, "observations", owner).unwrap();
            }
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let id = store.save_run(&run()).unwrap();
            for table in ["observations", "outputs"] {
                let rows = raw.read(|s| s.query(table, None, &[], None, None).map_err(Db::kit)).unwrap();
                let saved = rows.iter().find(|r| r.get("id") == Some(&text(&id))).unwrap();
                assert_eq!(saved.get("serial"), Some(&TypedValue::Int(91)), "{table}");
            }
            named_once(&store, "test");
        }
    };
}
serial_case!(s5_d14_observation_serial, "observations", "outputs");
serial_case!(s5_d14_output_serial, "outputs", "observations");

#[test]
fn s5_rework_serials_with_shared_id_are_named_separately() {
    let (dir, raw) = fixture();
    for table in ["observations", "outputs"] {
        plant(&raw, table, "serial", text("not-an-integer")).unwrap();
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run()).unwrap();
    let unread: Vec<_> = store.unread_calls().into_iter().filter(|item| item.name == "test").collect();
    assert_eq!(unread.len(), 2, "{unread:?}");
    for item in unread {
        assert_eq!(item.reason, "its serial cannot be read");
    }
}

#[test]
fn s5_d14_hold_serial() {
    let (dir, raw) = fixture();
    plant(&raw, "holds", "serial", text("not-an-integer")).unwrap();
    let mut high = row("holds");
    high.insert("id".into(), text("high"));
    high.insert("serial".into(), TypedValue::Int(90));
    plant_row(&raw, "holds", high).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.start_call(&CallStart { pid: 1, started_ms: 1, folder: dir.path().join("work"), commit: None, kind: CallKind::Prove }).unwrap();
    store.hold_answered(&["new-result".into()], &[], &[]).unwrap();
    let rows = raw.read(|s| s.query("holds", None, &[], None, None).map_err(Db::kit)).unwrap();
    let saved = rows.iter().find(|r| r.get("id") == Some(&text("new-result"))).unwrap();
    assert_eq!(saved.get("serial"), Some(&TypedValue::Int(91)));
    let unread: Vec<_> = store.unread_calls().into_iter().filter(|u| u.kind == UnreadKind::Hold).collect();
    assert_eq!(unread.len(), 1, "{unread:?}");
}

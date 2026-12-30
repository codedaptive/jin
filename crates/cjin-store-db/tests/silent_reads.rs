use ccsrv_db::{
    persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{BuildReads, CallKind, CallStart, History, HeldTest, Inventories, Live, Newest, Observations, Paths, Prune, Receipt, Receipts, RegistrationIndex, SavedRun, UnreadKind, REPEATED_FAULT};
use cjin_store_db::{open_store, store_path};
use std::collections::BTreeMap;
use tempfile::TempDir;

type Values = BTreeMap<String, TypedValue>;

fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.into())
}

fn fixture() -> (TempDir, Db) {
    fixture_with_relaxed(None)
}

fn fixture_with_relaxed(relaxed: Option<(&str, Option<&str>)>) -> (TempDir, Db) {
    let dir = tempfile::tempdir().unwrap();
    let table = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|s| s.to_string()).collect())
    };
    let tables = vec![
        table("observations", vec![C::text("id"), C::text("test"), C::text("key"), C::text("outcome"), C::int("forgotten"), C::int("time"), C::text("caller"), C::int("versions"), C::text("build").nullable(), C::text("reason").nullable(), C::int("duration_ms").nullable(), C::int("serial")], &["id"]),
        table("outputs", vec![C::text("id"), C::text("text"), C::int("serial")], &["id"]),
        table("holds", vec![C::text("holder"), C::text("name"), C::text("what"), C::text("id"), C::int("serial")], &["holder", "name", "what", "id"]),
        table("last_faults", vec![C::text("test"), C::text("message")], &["test"]),
        table("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], &["receipt", "name"]),
        table("findings", vec![C::text("id"), C::text("kind"), C::text("test"), C::text("files"), C::text("message"), C::int("time")], &["id"]),
        table("registrations", vec![C::text("test"), C::text("key"), C::int("duration_ms").nullable(), C::text("platform"), C::int("time")], &["test", "key"]),
        table("registration_rows", vec![C::text("test"), C::text("key"), C::text("kind"), C::text("name"), C::text("hash")], &["test", "key", "kind", "name"]),
        table("inventory", vec![C::text("source"), C::text("key"), C::text("tests"), C::int("time")], &["source", "key"]),
        table("inventory_files", vec![C::text("source"), C::text("key"), C::text("files")], &["source", "key"]),
        table("inventory_rows", vec![C::text("source"), C::text("key"), C::text("kind"), C::text("name"), C::text("hash")], &["source", "key", "kind", "name"]),
        table("groups", vec![C::text("name"), C::text("hash"), C::text("kind"), C::text("member"), C::text("member_hash")], &["name", "hash", "kind", "member"]),
        table("paths", vec![C::text("kind"), C::text("name"), C::text("hash"), C::text("test"), C::text("key")], &["kind", "name", "hash", "test", "key"]),
        table("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], &["scope", "owner", "key"]),
        table("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]),
        table("input_members", vec![C::text("digest"), C::int("position")], &["digest", "position"]),
        table("receipts", vec![C::text("id"), C::text("node"), C::text("level"), C::text("code"), C::text("outcome"), C::text("tests"), C::text("children"), C::int("sequence")], &["id"]),
        table("receipt_states", vec![C::text("id"), C::text("node"), C::text("level"), C::text("files"), C::text("outside"), C::int("sequence"), C::int("complete")], &["id"]),
        table("receipt_tests", vec![C::text("test"), C::text("receipt")], &["test", "receipt"]),
        table("receipt_children", vec![C::text("child"), C::text("receipt")], &["child", "receipt"]),
        table("test_programs", vec![C::text("test"), C::text("program")], &["test", "program"]),
        table("crate_builds", vec![C::text("unit"), C::text("artifact"), C::text("reads"), C::text("time").nullable()], &["unit", "artifact"]),
        table("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]),
        table("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], &["position"]),
        table("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]),
        table("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], &["scope", "owner", "key"]),
        table("env_digest_pending", vec![C::int("slot")], &["slot"]),
        table("prune_cursor", vec![C::int("slot"), C::text("cursor").nullable()], &["slot"]),
        table("input_blocks", vec![C::int("id").nullable(), C::text("data")], &["id"]),
        table("groups", vec![C::text("name"), C::text("hash"), C::text("kind"), C::text("member"), C::text("member_hash")], &["name", "hash", "kind", "member"]),
        table("row_hashes", vec![C::text("kind"), C::text("name"), C::text("hash")], &["kind", "name", "hash"]),
        table("invocations", vec![C::text("id"), C::text("caller"), C::text("kind"), C::text("reason"), C::int("picked"), C::int("answered"), C::int("ran"), C::int("refused"), C::int("seconds")], &["id"]),
    ];
    if let Some((name, untyped)) = relaxed {
        let mut table = tables.iter().find(|table| table.name == name).unwrap().clone();
        for column in &mut table.columns {
            column.nullable = true;
            if Some(column.name.as_str()) == untyped {
                *column = C::blob(&column.name).nullable();
            }
        }
        table.unique_constraints = vec![std::mem::take(&mut table.primary_key)];
        drop(Db::open(&store_path(dir.path(), "proof"), &SchemaDeclaration::new("ccjin", 22, vec![table]), OpenMode::Write).unwrap());
    }
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let db = Db::open(&store_path(dir.path(), "proof"), &SchemaDeclaration::new("ccjin", 22, tables), OpenMode::Write).unwrap();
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

fn s5b_case(operation: &str, column: &str) {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let repeated = operation == "update_faults";
    for test in ["bad", "good"] {
        if repeated {
            store.save_feedback(REPEATED_FAULT, &[test.into()], "original").unwrap();
        } else {
            store.save_pending(test, "original", &[]).unwrap();
        }
    }
    let rows = raw.read(|s| s.query("findings", None, &[], None, None).map_err(Db::kit)).unwrap();
    let target = rows.iter().find(|r| r.get(if repeated { "files" } else { "test" }) == Some(&text("bad"))).unwrap();
    let peer = rows.iter().find(|r| r.get(if repeated { "files" } else { "test" }) == Some(&text("good"))).unwrap();
    let target_id = target.get("id").unwrap().clone();
    let peer_id = peer.get("id").unwrap().clone();
    let mut expected: Values = ["id", "kind", "test", "files", "message", "time"].into_iter()
        .map(|name| (name.into(), target.get(name).unwrap().clone())).collect();
    expected.insert(column.into(), TypedValue::Blob(vec![0xff]));
    let which = StoragePredicate::Eq(Column::new("findings", "id"), target_id.clone());
    raw.write(|s| s.update("findings", [(column.into(), TypedValue::Blob(vec![0xff]))].into(), &which)
        .map(|_| ()).map_err(Db::kit)).unwrap();

    match operation {
        "save_pending" => for test in ["bad", "good"] { store.save_pending(test, "new", &[]).unwrap(); },
        "clear_pending" => store.clear_pending(&["bad", "good"]).unwrap(),
        "save_findings" => {
            let bad = ["bad".into()];
            let good = ["good".into()];
            store.save_findings(&[
                cjin_store::Finding::Feedback { kind: "pending", tests: &bad, message: "new".into() },
                cjin_store::Finding::Feedback { kind: "pending", tests: &good, message: "new".into() },
            ]).unwrap();
        }
        "update_faults" => { store.update_faults(&["bad", "good"], &Default::default()).unwrap(); }
        _ => panic!("unknown operation"),
    }

    let rows = raw.read(|s| s.query("findings", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert!(rows.iter().any(|r| expected.iter().all(|(key, value)| r.get(key) == Some(value))), "{operation} {column}: {rows:?}");
    if column == "id" && matches!(operation, "save_pending" | "save_findings") {
        let inserted = rows.iter().find(|r| r.get("id") == Some(&target_id)).unwrap();
        assert_eq!(inserted.get("message"), Some(&text("new")), "{operation} {column}");
    }
    let peer = rows.iter().find(|r| r.get("id") == Some(&peer_id));
    if matches!(operation, "clear_pending" | "update_faults") {
        assert!(peer.is_none(), "{operation} {column}: {peer:?}");
    } else {
        assert_eq!(peer.unwrap().get("message"), Some(&text("new")), "{operation} {column}");
    }
    let owner = if repeated && matches!(column, "id" | "kind" | "files") || !repeated && column == "test" {
        "the store's findings"
    } else {
        "bad"
    };
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{operation} {column}: {unread:?}");
    assert_eq!(unread[0].name, owner, "{operation} {column}");
    assert!(unread[0].reason.contains(column), "{operation} {column}: {unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is not shown." });
}

macro_rules! s5b_cases {
    ($operation:literal; $( $name:ident: $column:literal ),+ $(,)?) => {
        $( #[test] fn $name() { s5b_case($operation, $column); } )+
    };
}

s5b_cases!("save_pending";
    s5b_save_pending_files: "files", s5b_save_pending_message: "message", s5b_save_pending_kind: "kind",
    s5b_save_pending_test: "test", s5b_save_pending_id: "id");
s5b_cases!("clear_pending";
    s5b_clear_pending_files: "files", s5b_clear_pending_message: "message", s5b_clear_pending_kind: "kind",
    s5b_clear_pending_test: "test", s5b_clear_pending_id: "id");
s5b_cases!("save_findings";
    s5b_save_findings_files: "files", s5b_save_findings_message: "message", s5b_save_findings_kind: "kind",
    s5b_save_findings_test: "test", s5b_save_findings_id: "id");
s5b_cases!("update_faults";
    s5b_update_faults_files: "files", s5b_update_faults_message: "message", s5b_update_faults_kind: "kind",
    s5b_update_faults_test: "test", s5b_update_faults_id: "id");

fn s5b_unreadable_id(kind: &str, damage_test: bool) {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    if kind == "pending" {
        store.save_pending("bad", "original", &[]).unwrap();
        store.save_pending("good", "original", &[]).unwrap();
    } else {
        store.save_feedback(kind, &["bad".into()], "original").unwrap();
        store.save_feedback(kind, &["good".into()], "original").unwrap();
    }
    let rows = raw.read(|s| s.query("findings", None, &[], None, None).map_err(Db::kit)).unwrap();
    let identity = if kind == "pending" { "test" } else { "files" };
    let target = rows.iter().find(|r| r.get(identity) == Some(&text("bad"))).unwrap();
    let target_id = target.get("id").unwrap().clone();
    let peer_id = rows.iter().find(|r| r.get(identity) == Some(&text("good"))).unwrap().get("id").unwrap().clone();
    let mut expected: Values = ["id", "kind", "test", "files", "message", "time"].into_iter()
        .map(|column| (column.into(), target.get(column).unwrap().clone())).collect();
    let damage = TypedValue::Blob(vec![0xff]);
    expected.insert("id".into(), damage.clone());
    let mut changes = [("id".into(), damage.clone())].into_iter().collect::<Values>();
    let second_column = if kind == "pending" { "test" } else { "files" };
    if damage_test {
        expected.insert(second_column.into(), damage.clone());
        changes.insert(second_column.into(), damage);
    }
    let which = StoragePredicate::Eq(Column::new("findings", "id"), target_id.clone());
    raw.write(|s| s.update("findings", changes, &which).map(|_| ()).map_err(Db::kit)).unwrap();
    if kind == "pending" {
        store.save_pending("bad", "new", &[]).unwrap();
        store.save_pending("good", "new", &[]).unwrap();
    } else {
        let bad = ["bad".into()];
        let good = ["good".into()];
        store.save_findings(&[
            cjin_store::Finding::Feedback { kind: "slow", tests: &bad, message: "new".into() },
            cjin_store::Finding::Feedback { kind: "slow", tests: &good, message: "new".into() },
        ]).unwrap();
    }
    let rows = raw.read(|s| s.query("findings", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert!(rows.iter().any(|r| expected.iter().all(|(key, value)| r.get(key) == Some(value))));
    for id in [&target_id, &peer_id] {
        let written = rows.iter().find(|r| r.get("id") == Some(id)).unwrap();
        assert_eq!(written.get("message"), Some(&text("new")));
    }
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, if kind == "pending" && !damage_test { "bad" } else { "the store's findings" });
    assert!(unread[0].reason.contains("id"));
    if damage_test { assert!(unread[0].reason.contains(second_column), "{unread:?}"); }
}

macro_rules! s5b_unreadable_id_cases {
    ($($name:ident: $kind:literal, $damage_test:literal);+ $(;)?) => {
        $(#[test] fn $name() { s5b_unreadable_id($kind, $damage_test); })+
    };
}

s5b_unreadable_id_cases!(
    s5b_pending_unreadable_id: "pending", false;
    s5b_pending_unreadable_id_and_test: "pending", true;
    s5b_slow_unreadable_id: "slow", false;
    s5b_slow_unreadable_id_and_files: "slow", true;
);

fn snapshot(db: &Db, table: &str, columns: &[&str]) -> Vec<Values> {
    db.read(|s| s.query(table, None, &[], None, None).map_err(Db::kit)).unwrap().iter().map(|row| {
        columns.iter().filter_map(|column| row.get(column).cloned().map(|value| ((*column).into(), value))).collect()
    }).collect()
}

fn run() -> SavedRun<'static> {
    SavedRun { test: "new-test", key: "new-key", rows: &[], duration_ms: Some(1), platform: "p", outcome: "pass", reason: None, output: "", caller: "caller", group: None }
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

#[test]
fn s1b_rows_of_does_not_name_a_link_outside_the_readable_prefix() {
    let (dir, raw) = fixture();
    let link = [("scope".into(), TypedValue::Blob(vec![0xff])), ("owner".into(), text("test")),
        ("key".into(), text("key")), ("digest".into(), text("digest"))].into();
    plant_row(&raw, "input_links", link).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(store.rows_of("test", "key").unwrap().is_empty());
    assert!(store.unread_calls().is_empty());
}

#[test]
fn s1b_readers_include_a_link_with_a_blob_digest_for_an_unrelated_change() {
    let (dir, raw) = fixture();
    let link = [("scope".into(), text("test")), ("owner".into(), text("reader")),
        ("key".into(), text("key")), ("digest".into(), TypedValue::Blob(vec![0xff]))].into();
    plant_row(&raw, "input_links", link).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let readers = store.readers(cjin_rows::WT, "unrelated.rs").unwrap();
    assert!(readers.contains(&("reader".into(), "key".into())), "{readers:?}");
}

#[test]
fn s1b_registrations_of_marks_lost_link_missing_but_keeps_explicit_empty_set() {
    let (dir, raw) = fixture();
    let digest = cjin_rows::program_hash(b"[]");
    plant_row(&raw, "input_sets", [("digest".into(), text(&digest)), ("members".into(), text("[]"))].into()).unwrap();
    for (test, owner, serial) in [("lost", TypedValue::Blob(vec![0xff]), 1), ("empty", text("empty"), 2)] {
        let mut registration = row("registrations");
        registration.insert("test".into(), text(test));
        plant_row(&raw, "registrations", registration).unwrap();
        let mut observation = row("observations");
        observation.insert("id".into(), text(test));
        observation.insert("test".into(), text(test));
        observation.insert("serial".into(), TypedValue::Int(serial));
        plant_row(&raw, "observations", observation).unwrap();
        plant_row(&raw, "input_links", [("scope".into(), text("test")), ("owner".into(), owner),
            ("key".into(), text("key")), ("digest".into(), text(&digest))].into()).unwrap();
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let found = store.registrations_of(&["lost".into(), "empty".into()]).unwrap();
    assert_eq!(found.latest_key.get("lost"), Some(&Newest::Unusable("key".into())));
    assert_eq!(found.missing.get("lost").and_then(|keys| keys.get("key")).map(String::as_str), Some(cjin_store::UNREADABLE_INPUTS));
    assert!(found.unreadable_inputs.get("lost").is_some_and(|keys| keys.contains("key")));
    assert!(!found.by_test.get("lost").is_some_and(|keys| keys.contains_key("key")));
    assert_eq!(found.latest_key.get("empty"), Some(&Newest::Usable("key".into())));
    assert!(found.by_test.get("empty").and_then(|keys| keys.get("key")).is_some_and(|rows| rows.is_empty()));
    assert!(!found.missing.get("empty").is_some_and(|keys| keys.contains_key("key")));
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
fn s5b_update_faults_empty_inputs_names_and_preserves_unreadable_test() {
    let (dir, raw) = fixture();
    let damaged = TypedValue::Blob(vec![0xff]);
    plant(&raw, "last_faults", "test", damaged.clone()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(store.update_faults(&[], &Default::default()).unwrap().is_empty());
    let rows = raw.read(|s| s.query("last_faults", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("test"), Some(&damaged));
    assert_eq!(rows[0].get("message"), Some(&text("fault")));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "the store's last faults");
    assert!(unread[0].reason.contains("test"), "{unread:?}");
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

macro_rules! s5_bad_config_read {
    ($name:ident, $column:literal, $read:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let receipt = proof("absent");
            store.save_receipt(&receipt).unwrap();
            let mut values = row("receipt_caller_env");
            values.insert("receipt".into(), text(&receipt.id()));
            values.insert("name".into(), text("=config_digest"));
            values.insert($column.into(), TypedValue::Blob(vec![0xff]));
            plant_row(&raw, "receipt_caller_env", values).unwrap();
            ($read)(&store, &receipt);
            ($read)(&store, &receipt);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "repo zut code");
            assert_eq!(unread[0].kind, UnreadKind::Receipt);
            assert!(unread[0].reason.contains($column), "{unread:?}");
        }
    };
}

s5_bad_config_read!(s5_followup_d6_receipt, "value", |store: &cjin_store_db::Database, receipt: &Receipt| {
    assert_eq!(store.receipt(&receipt.id()), Ok(None));
});
s5_bad_config_read!(s5_followup_d6_receipt_bad_lookup_name, "name", |store: &cjin_store_db::Database, receipt: &Receipt| {
    assert_eq!(store.receipt(&receipt.id()), Ok(None));
});
s5_bad_config_read!(s5_followup_d6_receipt_for, "value", |store: &cjin_store_db::Database, _: &Receipt| {
    assert_eq!(store.receipt_for("repo", "zut", "code"), Ok(None));
});
s5_bad_config_read!(s5_followup_d6_latest_receipt, "value", |store: &cjin_store_db::Database, _: &Receipt| {
    assert_eq!(store.latest_receipt("repo", "zut"), Ok(None));
});
s5_bad_config_read!(s5_followup_d6_config_digest_of_receipt, "value", |store: &cjin_store_db::Database, receipt: &Receipt| {
    assert_eq!(store.config_digest_of_receipt(&receipt.id()), Ok(None));
});

macro_rules! s5_bad_config_resave {
    ($name:ident, $save:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let receipt = proof("absent");
            let env = Default::default();
            assert_eq!(store.save_receipt_with_config(&receipt, &env, "original"), Ok(receipt.id()));
            let which = StoragePredicate::Eq(Column::new("receipt_caller_env", "receipt"), text(&receipt.id()));
            raw.write(|s| s.update("receipt_caller_env", [("value".into(), TypedValue::Blob(vec![0xff]))].into(), &which).map(|_| ()).map_err(Db::kit)).unwrap();
            let tables: &[(&str, &[&str])] = &[
                ("receipts", &["id", "node", "level", "code", "outcome", "tests", "children", "sequence"]),
                ("receipt_states", &["id", "node", "level", "files", "outside", "sequence", "complete"]),
                ("receipt_tests", &["test", "receipt"]), ("receipt_children", &["child", "receipt"]),
                ("receipt_caller_env", &["receipt", "name", "value"]),
            ];
            let before: Vec<_> = tables.iter().map(|(table, columns)| snapshot(&raw, table, columns)).collect();
            for _ in 0..2 {
                assert_eq!(($save)(&store, &receipt), Ok(receipt.id()));
                let after: Vec<_> = tables.iter().map(|(table, columns)| snapshot(&raw, table, columns)).collect();
                assert_eq!(after, before);
            }
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "repo zut code");
            assert_eq!(unread[0].kind, UnreadKind::Receipt);
            assert!(unread[0].reason.contains("value"), "{unread:?}");
            store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
            assert!(snapshot(&raw, "receipts", &["id"]).is_empty());
            assert!(snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]).is_empty());
            assert_eq!(store.save_receipt_with_config(&receipt, &env, "replacement"), Ok(receipt.id()));
            assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt.clone())));
            assert_eq!(store.config_digest_of_receipt(&receipt.id()), Ok(Some("replacement".into())));
        }
    };
}

s5_bad_config_resave!(s5_followup_d6_plain_resave_and_prune, |store: &cjin_store_db::Database, receipt: &Receipt| {
    store.save_receipt(receipt)
});
s5_bad_config_resave!(s5_followup_d6_config_resave_and_prune, |store: &cjin_store_db::Database, receipt: &Receipt| {
    store.save_receipt_with_config(receipt, &Default::default(), "replacement")
});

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

macro_rules! caller_env_read_order {
    ($name:ident, $mode:expr, $env_first:expr, $reader:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let receipt = proof("absent");
            let writer = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            writer.save_receipt_with_config(&receipt, &Default::default(), "settings").unwrap();
            drop(writer);
            for name in ["ENV", "SECOND_ENV"] {
                let mut values = row("receipt_caller_env");
                values.insert("receipt".into(), text(&receipt.id()));
                values.insert("name".into(), text(name));
                values.insert("value".into(), TypedValue::Blob(b"private-caller-secret".to_vec()));
                plant_row(&raw, "receipt_caller_env", values).unwrap();
            }
            let store = open_store(dir.path(), "proof", "proof", $mode).unwrap();
            let digest = "8527d348cad2e72f8469c660a8f0b7fbc37ee6ab8f893220808735ffb6731af5";
            let expected: cjin_store::CallerEnv = [
                ("ENV".into(), cjin_store::CallerEnvValue::Digest(digest.into())),
                ("SECOND_ENV".into(), cjin_store::CallerEnvValue::Digest(digest.into())),
            ].into();
            let read_env = || assert_eq!(store.caller_env_of_receipt(&receipt.id()), Ok(Some(expected.clone())));
            let read_receipt = || match $reader {
                "receipt" => assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt.clone()))),
                "receipt_for" => assert_eq!(store.receipt_for("repo", "zut", "code"), Ok(Some(receipt.clone()))),
                "latest_receipt" => assert_eq!(store.latest_receipt("repo", "zut"), Ok(Some(receipt.clone()))),
                "config" => assert_eq!(store.config_digest_of_receipt(&receipt.id()), Ok(Some("settings".into()))),
                _ => unreachable!(),
            };
            if $env_first { read_env(); read_receipt(); } else { read_receipt(); read_env(); }
            read_receipt();
            read_env();
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 2, "{unread:?}");
            for name in ["ENV", "SECOND_ENV"] {
                let matching: Vec<_> = unread.iter().filter(|item| item.name == name).collect();
                assert_eq!(matching.len(), 1, "{unread:?}");
                assert!(matching[0].reason.contains("value"), "{unread:?}");
                let reported = format!("{matching:?} {}", matching[0]);
                assert!(!reported.contains("private-caller-secret"));
                assert!(!reported.contains(digest));
            }
            let stored = |name: &str| {
                let rows = snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]);
                rows.into_iter().find(|row| row.get("name") == Some(&text(name))).unwrap()["value"].clone()
            };
            let persisted = if matches!($mode, OpenMode::Write) { text(digest) }
                else { TypedValue::Blob(b"private-caller-secret".to_vec()) };
            for name in ["ENV", "SECOND_ENV"] { assert_eq!(stored(name), persisted); }
            drop(store);
            let reopened = open_store(dir.path(), "proof", "proof", OpenMode::ReadOnly).unwrap();
            assert_eq!(reopened.caller_env_of_receipt(&receipt.id()), Ok(Some(expected)));
            for name in ["ENV", "SECOND_ENV"] { assert_eq!(stored(name), persisted); }
            let unread_again = reopened.unread_calls();
            if matches!($mode, OpenMode::ReadOnly) {
                assert_eq!(unread_again.len(), 2, "{unread_again:?}");
                for name in ["ENV", "SECOND_ENV"] {
                    assert_eq!(unread_again.iter().filter(|item| item.name == name).count(), 1, "{unread_again:?}");
                }
            } else {
                assert!(unread_again.is_empty(), "{unread_again:?}");
            }
        }
    };
}

caller_env_read_order!(caller_env_receipt_first_write, OpenMode::Write, false, "receipt");
caller_env_read_order!(caller_env_env_first_write, OpenMode::Write, true, "receipt");
caller_env_read_order!(caller_env_receipt_first_read_only, OpenMode::ReadOnly, false, "receipt");
caller_env_read_order!(caller_env_env_first_read_only, OpenMode::ReadOnly, true, "receipt");
caller_env_read_order!(caller_env_receipt_for_first_write, OpenMode::Write, false, "receipt_for");
caller_env_read_order!(caller_env_env_before_receipt_for_write, OpenMode::Write, true, "receipt_for");
caller_env_read_order!(caller_env_receipt_for_first_read_only, OpenMode::ReadOnly, false, "receipt_for");
caller_env_read_order!(caller_env_env_before_receipt_for_read_only, OpenMode::ReadOnly, true, "receipt_for");
caller_env_read_order!(caller_env_latest_first_write, OpenMode::Write, false, "latest_receipt");
caller_env_read_order!(caller_env_env_before_latest_write, OpenMode::Write, true, "latest_receipt");
caller_env_read_order!(caller_env_latest_first_read_only, OpenMode::ReadOnly, false, "latest_receipt");
caller_env_read_order!(caller_env_env_before_latest_read_only, OpenMode::ReadOnly, true, "latest_receipt");
caller_env_read_order!(caller_env_config_first_write, OpenMode::Write, false, "config");
caller_env_read_order!(caller_env_env_before_config_write, OpenMode::Write, true, "config");
caller_env_read_order!(caller_env_config_first_read_only, OpenMode::ReadOnly, false, "config");
caller_env_read_order!(caller_env_env_before_config_read_only, OpenMode::ReadOnly, true, "config");

#[test]
fn s5_rework_unreadable_hash_in_shared_env_input_rows_makes_each_test_missing() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let rows = [cjin_rows::Row::new(cjin_rows::ENV, "A", "digest"), cjin_rows::Row::new(cjin_rows::ENV, "B", "other")];
    let first = SavedRun { test: "first", rows: &rows, ..run() };
    let second = SavedRun { test: "second", rows: &rows, ..run() };
    let ids = store.save_runs(&[first, second], &[]).unwrap();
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
fn s5_rework_prune_retains_linked_receipt_and_digests_env() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    store.save_receipt(&receipt).unwrap();
    let mut env = row("receipt_caller_env");
    env.insert("receipt".into(), text(&receipt.id()));
    env.insert("value".into(), TypedValue::Blob(vec![0xff]));
    plant_row(&raw, "receipt_caller_env", env).unwrap();
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert_eq!(snapshot(&raw, "receipts", &["id"]), vec![Values::from([
        ("id".into(), text(&receipt.id())),
    ])]);
    assert_eq!(snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]), vec![Values::from([
        ("receipt".into(), text(&receipt.id())), ("name".into(), text("ENV")),
        ("value".into(), text("a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89")),
    ])]);
    assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt)));
}

#[test]
fn s5_rework_prune_removes_env_for_absent_receipt_owners() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let digest = "a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89";
    for (owner, name, value) in [
        ("orphan-blob", "BLOB", TypedValue::Blob(vec![0xff])),
        ("orphan-digest", "DIGEST", text(digest)),
        ("orphan-read", "READ", TypedValue::Blob(vec![0xff])),
    ] {
        let mut env = row("receipt_caller_env");
        env.insert("receipt".into(), text(owner));
        env.insert("name".into(), text(name));
        env.insert("value".into(), value);
        plant_row(&raw, "receipt_caller_env", env).unwrap();
    }
    assert_eq!(store.caller_env_of_receipt("orphan-read"), Ok(None));
    let rows = snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]);
    assert!(rows.iter().any(|row| row.get("receipt") == Some(&text("orphan-read"))
        && row.get("value") == Some(&text(digest))), "{rows:?}");
    assert!(rows.iter().any(|row| row.get("receipt") == Some(&text("orphan-blob"))
        && row.get("value") == Some(&TypedValue::Blob(vec![0xff]))), "{rows:?}");
    assert!(rows.iter().any(|row| row.get("receipt") == Some(&text("orphan-digest"))
        && row.get("value") == Some(&text(digest))), "{rows:?}");
    drop(store);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let mut env = row("receipt_caller_env");
    env.insert("receipt".into(), text("orphan-unreadable-name"));
    env.insert("name".into(), TypedValue::Blob(b"PRIVATE_NAME_BYTES".to_vec()));
    env.insert("value".into(), text(digest));
    plant_row(&raw, "receipt_caller_env", env).unwrap();
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert!(snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]).is_empty());
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 4, "{unread:?}");
    let damaged: Vec<_> = unread.iter().filter(|item| !["BLOB", "DIGEST", "READ"].contains(&item.name.as_str())).collect();
    assert_eq!(damaged.len(), 1, "{unread:?}");
    assert_eq!(damaged[0].name, "orphan-unreadable-name");
    assert!(damaged[0].reason.contains("its name cannot be read"), "{unread:?}");
    assert_eq!(damaged[0].kind, UnreadKind::StoredRecord { meaning: "the prune removed it." });
    let line = damaged[0].to_string();
    assert!(!line.contains("PRIVATE_NAME_BYTES"));
    assert!(!line.contains(&format!("{:?}", b"PRIVATE_NAME_BYTES".to_vec())));
    assert!(unread.iter().filter(|item| ["BLOB", "DIGEST", "READ"].contains(&item.name.as_str()))
        .all(|item| item.kind == UnreadKind::StoredRecord { meaning: "the prune removed it." }
            && item.reason == "its receipt is missing"), "{unread:?}");
    let mut names: Vec<_> = unread.iter().map(|item| item.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["BLOB", "DIGEST", "READ", "orphan-unreadable-name"]);
}

#[test]
fn s5_orphan_receipt_env_is_named_only_by_prune() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    let env = [("GOOD".into(), cjin_store::CallerEnvValue::Unset)].into();
    store.save_receipt_with_caller_env(&receipt, &env).unwrap();
    plant(&raw, "receipt_caller_env", "receipt", TypedValue::Blob(vec![0xff])).unwrap();
    assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt.clone())));
    assert_eq!(store.caller_env_of_receipt(&receipt.id()), Ok(Some(env)));
    assert!(store.unread_calls().is_empty());
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    let rows = snapshot(&raw, "receipt_caller_env", &["receipt", "name", "value"]);
    assert!(rows.iter().all(|row| row.get("receipt") != Some(&TypedValue::Blob(vec![0xff]))));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(unread[0].reason.contains("receipt"), "{unread:?}");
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
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let expected = [("ENV".into(), cjin_store::CallerEnvValue::Digest(digest.into()))].into();
    assert_eq!(store.receipt(&receipt.id()), Ok(Some(receipt.clone())));
    assert_eq!(store.caller_env_of_receipt(&receipt.id()), Ok(Some(expected)));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].name, receipt.id());
    assert_eq!(unread[0].kind, UnreadKind::EnvDigestRewritten { variable: "ENV".into() });
    let line = unread[0].to_string();
    let detail = line.strip_prefix(&unread[0].name).unwrap();
    assert!(detail.contains("ENV") && detail.contains("replaced") && detail.contains("digest"));
    assert!(!detail.contains("abc") && !detail.contains(digest));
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
    store.save_inventory_needing("source", "new-key", &[], &[], &[], None, &[]).unwrap();
    let rows = raw.read(|s| s.query("inventory", None, &[], None, None).map_err(Db::kit)).unwrap();
    let saved = rows.iter().find(|r| r.get("key") == Some(&text("new-key"))).unwrap();
    assert_eq!(saved.get("time"), Some(&TypedValue::Int(8_000_000_000_000_000_001)));
    named_once(&store, "source");
}

fn followup_insert(raw: &Db, table: &str, cells: &[(&str, TypedValue)]) {
    plant_row(raw, table, cells.iter().map(|(name, value)| ((*name).into(), value.clone())).collect()).unwrap();
}

fn followup_set(raw: &Db, members: &str, positions: &[i64]) -> String {
    let digest = cjin_rows::program_hash(members.as_bytes());
    followup_insert(raw, "input_sets", &[("digest", text(&digest)), ("members", text(members))]);
    for position in positions {
        followup_insert(raw, "input_members", &[("digest", text(&digest)), ("position", TypedValue::Int(*position))]);
    }
    digest
}

fn followup_link(raw: &Db, scope: &str, owner: &str, key: TypedValue, digest: &str) {
    followup_insert(raw, "input_links", &[
        ("scope", text(scope)), ("owner", text(owner)), ("key", key), ("digest", text(digest)),
    ]);
}

fn followup_registration(raw: &Db, test: &str, key: &str) {
    let mut registration = row("registrations");
    registration.insert("test".into(), text(test));
    registration.insert("key".into(), text(key));
    plant_row(raw, "registrations", registration).unwrap();
}

#[test]
fn followup_tests_for_paths_keeps_test_with_unreadable_direct_key() {
    let (dir, raw) = fixture();
    for key in ["a-key", "z-key"] {
        followup_registration(&raw, "reader", key);
    }
    followup_insert(&raw, "paths", &[
        ("kind", text(cjin_rows::WT)), ("name", text("src/a.rs")),
        ("hash", text("file-hash")), ("test", text("reader")),
        ("key", TypedValue::Blob(vec![0xff])),
    ]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let expected = std::collections::BTreeSet::from([
        ("reader".into(), "a-key".into()), ("reader".into(), "z-key".into()),
    ]);
    for _ in 0..2 {
        assert_eq!(store.tests_for_paths("src/a.rs", Some("file-hash")).unwrap(), expected);
        assert_eq!(store.unread_calls(), vec![cjin_store::Unread {
            kind: UnreadKind::InputRecord,
            name: "reader".into(), reason: "its key cannot be read".into(),
        }]);
    }
}

#[test]
fn followup_tests_for_paths_keeps_test_with_unreadable_link_key() {
    let (dir, raw) = fixture();
    for key in ["a-key", "z-key"] {
        followup_registration(&raw, "reader", key);
    }
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::WT)),
        ("name", text("src/a.rs")), ("hash", text("file-hash")),
    ]);
    let digest = followup_set(&raw, "[1]", &[1]);
    followup_link(&raw, "test", "reader", TypedValue::Blob(vec![0xff]), &digest);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let expected = std::collections::BTreeSet::from([
        ("reader".into(), "a-key".into()), ("reader".into(), "z-key".into()),
    ]);
    for _ in 0..2 {
        assert_eq!(store.tests_for_paths("src/a.rs", None).unwrap(), expected);
        let unread = store.unread_calls();
        assert_eq!(unread.len(), 1, "{unread:?}");
        assert_eq!(unread[0].name, "reader");
        assert_eq!(unread[0].reason, "its key cannot be read");
        let registrations = store.registrations_of(&["reader".into()]).unwrap();
        for key in ["a-key", "z-key"] {
            assert!(registrations.missing.get("reader").is_some_and(|keys| keys.contains_key(key)), "{key}");
        }
        assert_eq!(store.unread_calls(), unread);
    }
}

macro_rules! followup_scope_damage {
    ($name:ident, $owner:expr, $link_reason:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            followup_registration(&raw, "reader", "test-key");
            followup_insert(&raw, "input_rows", &[
                ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::WT)),
                ("name", text("src/a.rs")), ("hash", TypedValue::Blob(vec![0xff])),
            ]);
            let digest = followup_set(&raw, "[1]", &[1]);
            followup_insert(&raw, "input_links", &[
                ("scope", TypedValue::Blob(vec![0xff])), ("owner", $owner),
                ("key", text("test-key")), ("digest", text(&digest)),
            ]);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let registrations = store.registrations_of(&["reader".into()]).unwrap();
            assert!(!registrations.by_test.get("reader").is_some_and(|keys| keys.contains_key("test-key")));
            assert!(store.unread_calls().is_empty());
            assert!(store.tests_for_paths("src/a.rs", None).unwrap().is_empty());
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 2, "{unread:?}");
            assert!(unread.iter().any(|u| u.name == "the store's input links"
                && u.kind == (UnreadKind::StoredRecord { meaning: "it is missing." })
                && u.reason == $link_reason), "{unread:?}");
            assert!(unread.iter().any(|u| u.name == "the store's input sets" && u.kind == UnreadKind::InputRecord
                && u.reason == "its hash cannot be read"), "{unread:?}");
        }
    };
}

followup_scope_damage!(followup_tests_for_paths_scope_damage_attributes_input, text("reader"),
    "its scope cannot be read");
followup_scope_damage!(followup_tests_for_paths_scope_and_owner_damage_use_fallback, TypedValue::Blob(vec![0xfe]),
    "its owner cannot be read; its scope cannot be read");

macro_rules! followup_merged_link {
    ($name:ident, $direct_first:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            for key in ["z-key", "a-key"] { followup_registration(&raw, "reader", key); }
            let damaged = TypedValue::Blob(vec![0xff]);
            followup_insert(&raw, "paths", &[
                ("kind", text(cjin_rows::WT)), ("name", text("src/a.rs")),
                ("hash", text("file-hash")), ("test", text("reader")), ("key", damaged.clone()),
            ]);
            followup_insert(&raw, "input_rows", &[
                ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::WT)),
                ("name", text("src/a.rs")), ("hash", text("file-hash")),
            ]);
            let digest = followup_set(&raw, "[1]", &[1]);
            followup_link(&raw, "test", "reader", damaged, &digest);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            if !$direct_first { store.registrations_of(&["reader".into()]).unwrap(); }
            assert_eq!(store.tests_for_paths("src/a.rs", None).unwrap(),
                [("reader".into(), "a-key".into()), ("reader".into(), "z-key".into())].into());
            if $direct_first { store.registrations_of(&["reader".into()]).unwrap(); }
            assert_eq!(store.unread_calls(), vec![cjin_store::Unread {
                kind: UnreadKind::InputRecord, name: "reader".into(), reason: "its key cannot be read".into(),
            }]);
        }
    };
}

followup_merged_link!(followup_tests_for_paths_direct_then_link_merges_damage, true);
followup_merged_link!(followup_tests_for_paths_link_then_direct_merges_damage, false);

#[test]
fn followup_groups_of_names_damaged_direct_member_of_linked_group() {
    let (dir, raw) = fixture();
    followup_insert(&raw, "groups", &[
        ("name", text("group-one")), ("hash", text("group-key")), ("kind", text(cjin_rows::WT)),
        ("member", text("src/a.rs")), ("member_hash", TypedValue::Blob(vec![0xff])),
    ]);
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::WT)),
        ("name", text("src/a.rs")), ("hash", text("file-hash")),
    ]);
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(2)), ("kind", text(cjin_rows::GROUP)),
        ("name", text("group-one")), ("hash", text("group-key")),
    ]);
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(3)), ("kind", text(cjin_rows::WT)),
        ("name", text("src/b.rs")), ("hash", TypedValue::Blob(vec![0xff])),
    ]);
    let members = followup_set(&raw, "[1,3]", &[1, 3]);
    let group = followup_set(&raw, "[2,3]", &[2, 3]);
    followup_link(&raw, "group", "group-one", text("group-key"), &members);
    followup_link(&raw, "test", "reader", text("test-key"), &group);
    followup_registration(&raw, "reader", "test-key");
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let wanted = [("group-one".into(), "group-key".into())];
    for _ in 0..2 {
        let groups = store.groups_of(&wanted).unwrap();
        assert!(!groups.contains_key(&wanted[0]));
        let registrations = store.registrations_of(&["reader".into()]).unwrap();
        assert!(registrations.missing.get("reader").is_some_and(|keys| keys.contains_key("test-key")));
        let unread = store.unread_calls();
        assert_eq!(unread.len(), 2, "{unread:?}");
        assert!(unread.iter().all(|found| found.name == "reader"), "{unread:?}");
        let mut reasons: Vec<_> = unread.iter().map(|found| found.reason.as_str()).collect();
        reasons.sort_unstable();
        assert_eq!(reasons, ["its hash cannot be read", "its member_hash cannot be read"]);
    }
}

#[test]
fn followup_direct_group_names_damaged_member_under_test_owner() {
    let (dir, raw) = fixture();
    for (member, hash) in [("src/a.rs", TypedValue::Blob(vec![0xff])), ("src/b.rs", text("good-hash"))] {
        followup_insert(&raw, "groups", &[
            ("name", text("group-one")), ("hash", text("group-key")), ("kind", text(cjin_rows::WT)),
            ("member", text(member)), ("member_hash", hash),
        ]);
    }
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::GROUP)),
        ("name", text("group-one")), ("hash", text("group-key")),
    ]);
    let group = followup_set(&raw, "[1]", &[1]);
    for test in ["alpha", "beta"] {
        followup_registration(&raw, test, "test-key");
        followup_link(&raw, "test", test, text("test-key"), &group);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let wanted = [("group-one".into(), "group-key".into())];
    assert!(!store.groups_of(&wanted).unwrap().contains_key(&wanted[0]));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(unread[0].name == "alpha" || unread[0].name == "beta", "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is missing." });
    assert_eq!(unread[0].reason, "its member_hash cannot be read");
    assert!(!store.groups_of(&wanted).unwrap().contains_key(&wanted[0]));
    assert_eq!(store.unread_calls(), unread);
}

#[test]
fn followup_groups_of_rejects_shared_set_with_damaged_member() {
    let (dir, raw) = fixture();
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(1)), ("kind", text(cjin_rows::WT)),
        ("name", text("src/a.rs")), ("hash", TypedValue::Blob(vec![0xff])),
    ]);
    followup_insert(&raw, "input_rows", &[
        ("position", TypedValue::Int(2)), ("kind", text(cjin_rows::WT)),
        ("name", text("src/b.rs")), ("hash", text("good-hash")),
    ]);
    let digest = followup_set(&raw, "[1,2]", &[1, 2]);
    followup_link(&raw, "group", "group-one", text("group-key"), &digest);
    for test in ["alpha", "beta"] {
        followup_registration(&raw, test, "test-key");
        followup_link(&raw, "test", test, text("test-key"), &digest);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let wanted = [("group-one".into(), "group-key".into())];
    for _ in 0..2 {
        assert!(!store.groups_of(&wanted).unwrap().contains_key(&wanted[0]));
        let unread = store.unread_calls();
        assert_eq!(unread.len(), 1, "{unread:?}");
        assert!(unread[0].name == "alpha" || unread[0].name == "beta", "{unread:?}");
        assert_eq!(unread[0].reason, "its hash cannot be read");
        let owner = unread[0].name.clone();
        let registrations = store.registrations_of(&["alpha".into(), "beta".into()]).unwrap();
        for test in ["alpha", "beta"] {
            assert!(registrations.missing.get(test).is_some_and(|keys| keys.contains_key("test-key")), "{test}");
        }
        let merged = store.unread_calls();
        assert_eq!(merged.len(), 1, "{merged:?}");
        assert_eq!(merged[0].name, owner);
    }
}

#[test]
fn s2a_groups_of_missing_on_unreadable_member_hash() {
    let (dir, raw) = fixture();
    plant_row(&raw, "groups", [
        ("name".into(), text("group-one")), ("hash".into(), text("group-key")),
        ("kind".into(), text(cjin_rows::WT)), ("member".into(), text("file.rs")),
        ("member_hash".into(), TypedValue::Blob(vec![0xff])),
    ].into()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let wanted = [("group-one".into(), "group-key".into())];
    for _ in 0..2 {
        assert!(!store.groups_of(&wanted).unwrap().contains_key(&wanted[0]));
    }
    build_named_once(&store, "group-one", "it is missing.");
    assert_eq!(store.unread_calls().len(), 1);
    assert_eq!(store.unread_calls()[0].reason, "its member_hash cannot be read");
}

#[test]
fn s2a_tests_for_paths_skips_unreadable_reader() {
    let (dir, raw) = fixture();
    plant_row(&raw, "paths", [
        ("kind".into(), text(cjin_rows::WT)), ("name".into(), text("file.rs")),
        ("hash".into(), text("file-hash")), ("test".into(), TypedValue::Blob(vec![0xff])),
        ("key".into(), text("test-key")),
    ].into()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for _ in 0..2 {
        assert!(store.tests_for_paths("file.rs", Some("file-hash")).unwrap().is_empty());
    }
    build_named_once(&store, "file.rs", "it is missing.");
    assert_eq!(store.unread_calls().len(), 1);
    assert_eq!(store.unread_calls()[0].reason, "its test cannot be read");
}

#[test]
fn s2a_readers_skips_group_with_unreadable_hash() {
    let (dir, raw) = fixture();
    plant_row(&raw, "groups", [
        ("name".into(), text("group-one")), ("hash".into(), TypedValue::Blob(vec![0xff])),
        ("kind".into(), text(cjin_rows::WT)), ("member".into(), text("file.rs")),
        ("member_hash".into(), text("file-hash")),
    ].into()).unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for _ in 0..2 {
        assert!(store.readers(cjin_rows::WT, "file.rs").unwrap().is_empty());
    }
    build_named_once(&store, "group-one", "it is missing.");
    assert_eq!(store.unread_calls().len(), 1);
    assert_eq!(store.unread_calls()[0].reason, "its hash cannot be read");
}

macro_rules! s2a_inventory_case {
    ($name:ident, $damage:literal, $reason:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            for key in ["key", "other"] {
                let mut listing = row("inventory");
                listing.insert("source".into(), text("cargo:root"));
                listing.insert("key".into(), text(key));
                listing.insert("tests".into(), text("[[],[],null]"));
                if key == "key" && ($damage == "inventory_key" || $damage == "tests") {
                    let column = if $damage == "inventory_key" { "key" } else { "tests" };
                    listing.insert(column.into(), TypedValue::Blob(vec![0xff]));
                }
                plant_row(&raw, "inventory", listing).unwrap();
            }
            if $damage == "row_key" || $damage == "row_name" {
                let mut member: Values = [
                    ("source".into(), text("cargo:root")), ("key".into(), text("key")),
                    ("kind".into(), text(cjin_rows::WT)), ("name".into(), text("file.rs")),
                    ("hash".into(), text("file-hash")),
                ].into();
                let column = if $damage == "row_key" { "key" } else { "name" };
                member.insert(column.into(), TypedValue::Blob(vec![0xff]));
                plant_row(&raw, "inventory_rows", member).unwrap();
            }
            let mut unrelated = row("inventory");
            unrelated.insert("source".into(), text("cargo:elsewhere"));
            unrelated.insert("tests".into(), text("[[],[],null]"));
            plant_row(&raw, "inventory", unrelated).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            for _ in 0..2 {
                let found = store.inventories_of("cargo:root").unwrap();
                let keys: Vec<_> = found.iter().map(|item| item.key.as_str()).collect();
                if $damage == "row_key" {
                    assert!(keys.is_empty(), "{keys:?}");
                } else {
                    assert_eq!(keys, ["other"]);
                }
            }
            let unrelated = store.inventories_of("cargo:elsewhere").unwrap();
            assert_eq!(unrelated.len(), 1);
            assert_eq!(unrelated[0].key, "key");
            build_named_once(&store, "the cargo listing of root", "it is missing, so its root is listed again.");
            assert_eq!(store.unread_calls().len(), 1);
            assert_eq!(store.unread_calls()[0].reason, $reason);
        }
    };
}

s2a_inventory_case!(s2a_inventories_unreadable_key, "inventory_key", "its key cannot be read");
s2a_inventory_case!(s2a_inventories_unreadable_tests, "tests", "its tests cannot be read");
s2a_inventory_case!(s2a_inventories_unreadable_row_key, "row_key", "a row of it has no readable key");
s2a_inventory_case!(s2a_inventories_unreadable_row_name, "row_name", "a row of it cannot be read");

#[test]
fn damaged_test_files_are_named_once_and_hold_no_file_time() {
    for (first_read, damage) in [
        (true, text(r#"[["case","tests/"],["case",42]]"#)),
        (false, TypedValue::Blob(vec![0xff])),
    ] {
        let (dir, raw) = fixture();
        let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let source = "cargo:root";
        let file = "tests/child.rs";
        store.save_inventory_needing(source, "bad", &[], &["case".into()], &[], None, &[("case".into(), "tests/".into())]).unwrap();
        store.save_inventory_needing(source, "good", &[], &["case".into()], &[], None, &[("case".into(), "other/".into())]).unwrap();
        store.save_runs(&[], &[cjin_store::FileTime { source, file, duration_ms: 17 }]).unwrap();
        let which = StoragePredicate::Eq(Column::new("inventory_files", "key"), text("bad"));
        raw.write(|s| s.update("inventory_files", [("files".into(), damage.clone())].into(), &which).map(|_| ()).map_err(Db::kit)).unwrap();
        if first_read {
            let inv = store.inventories_of(source).unwrap();
            assert_eq!(inv.len(), 1);
            assert_eq!(inv[0].key, "good");
            assert_eq!(store.unread_calls().len(), 1);
        }
        store.prune_all(&s5_prune_b_request()).unwrap();
        assert!(store.file_times_of(&[(source.into(), file.into())]).unwrap().is_empty());
        let unread = store.unread_calls();
        assert_eq!(unread.len(), 1, "{unread:?}");
        assert_eq!(unread[0].name, "the cargo listing of root");
        assert!(unread[0].reason.contains("test files"));
    }
}

macro_rules! s5_bad_inventory_save {
    ($name:ident, $column:literal, $damage:expr, $save:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let old = [cjin_rows::Row::new(cjin_rows::WT, "old", "old-hash")];
            store.save_inventory_needing("cargo:root", "key", &old, &["old-test".into()], &[], None, &[]).unwrap();
            plant_row(&raw, "inventory_rows", [
                ("source".into(), text("cargo:root")), ("key".into(), text("key")),
                ("kind".into(), text("wt")), ("name".into(), text("legacy")), ("hash".into(), text("legacy-hash")),
            ].into()).unwrap();
            let which = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("inventory", "source"), text("cargo:root")),
                StoragePredicate::Eq(Column::new("inventory", "key"), text("key")),
            ]);
            raw.write(|s| s.update("inventory", [($column.into(), $damage)].into(), &which).map(|_| ()).map_err(Db::kit)).unwrap();
            let tables: &[(&str, &[&str])] = &[
                ("inventory", &["source", "key", "tests", "time"]),
                ("inventory_rows", &["source", "key", "kind", "name", "hash"]),
                ("input_links", &["scope", "owner", "key", "digest"]),
                ("input_sets", &["digest", "members"]), ("input_members", &["digest", "position"]),
                ("input_rows", &["position", "kind", "name", "hash"]),
            ];
            let before: Vec<_> = tables.iter().map(|(table, columns)| snapshot(&raw, table, columns)).collect();
            assert_eq!(before[2].len(), 1);
            let new = [cjin_rows::Row::new(cjin_rows::WT, "new", "new-hash")];
            assert_eq!(($save)(&store, &new), Ok(()));
            let after: Vec<_> = tables.iter().map(|(table, columns)| snapshot(&raw, table, columns)).collect();
            assert_eq!(after, before);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            if $column == "source" {
                assert_eq!(unread[0].name, "the store's listings");
            } else {
                assert_eq!(unread[0].name, "the cargo listing of root");
            }
            assert!(unread[0].reason.contains($column), "{unread:?}");
            store.save_inventory_needing("cargo:root", "readable", &new, &["new-test".into()], &[], None, &[]).unwrap();
            let saved = store.inventories_of("cargo:root").unwrap();
            let saved = saved.iter().find(|item| item.key == "readable").unwrap();
            assert_eq!(saved.rows, new);
            assert_eq!(saved.tests, ["new-test"]);
        }
    };
}

s5_bad_inventory_save!(s5_followup_listing_needing_damaged_time_is_atomic, "time", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_inventory_needing("cargo:root", "key", rows, &["new-test".into()], &[], None, &[])
});
s5_bad_inventory_save!(s5_followup_failed_listing_damaged_time_is_atomic, "time", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_failed_inventory("cargo:root", "key", rows, "failure")
});
s5_bad_inventory_save!(s5_followup_listing_unreadable_tests_is_atomic, "tests", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_inventory_needing("cargo:root", "key", rows, &["new-test".into()], &[], None, &[])
});
s5_bad_inventory_save!(s5_followup_failed_listing_unreadable_tests_is_atomic, "tests", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_failed_inventory("cargo:root", "key", rows, "failure")
});
s5_bad_inventory_save!(s5_followup_listing_matching_key_bad_source, "source", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_inventory_needing("cargo:root", "key", rows, &["new-test".into()], &[], None, &[])
});
s5_bad_inventory_save!(s5_followup_failed_listing_matching_key_bad_source, "source", TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database, rows: &[cjin_rows::Row]| {
    store.save_failed_inventory("cargo:root", "key", rows, "failure")
});

macro_rules! replace_unreadable_listing_text {
    ($name:ident, $old_tests:expr, $failed:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let old = [cjin_rows::Row::new(cjin_rows::WT, "old", "old-hash")];
            store.save_inventory_needing("cargo:root", "key", &old, &["old-test".into()], &[], None, &[]).unwrap();
            plant_row(&raw, "inventory_rows", [
                ("source".into(), text("cargo:root")), ("key".into(), text("key")),
                ("kind".into(), text("wt")), ("name".into(), text("legacy")), ("hash".into(), text("legacy-hash")),
            ].into()).unwrap();
            let which = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("inventory", "source"), text("cargo:root")),
                StoragePredicate::Eq(Column::new("inventory", "key"), text("key")),
            ]);
            raw.write(|s| s.update("inventory", [("tests".into(), text($old_tests))].into(), &which).map(|_| ()).map_err(Db::kit)).unwrap();
            let columns = &["scope", "owner", "key", "digest"];
            let before = snapshot(&raw, "input_links", columns);
            assert_eq!(before.len(), 1);
            let new = [cjin_rows::Row::new(cjin_rows::WT, "new", "new-hash")];
            if $failed {
                store.save_failed_inventory("cargo:root", "key", &new, "failure").unwrap();
            } else {
                store.save_inventory_needing("cargo:root", "key", &new, &["new-test".into()], &[], None, &[]).unwrap();
            }
            let saved = store.inventories_of("cargo:root").unwrap();
            assert_eq!(saved.len(), 1);
            assert_eq!(saved[0].key, "key");
            assert_eq!(saved[0].rows, new);
            if $failed {
                assert_eq!(saved[0].failure.as_deref(), Some("failure"));
                assert!(saved[0].tests.is_empty());
            } else {
                assert_eq!(saved[0].tests, ["new-test"]);
                assert_eq!(saved[0].failure, None);
            }
            let after = snapshot(&raw, "input_links", columns);
            assert_eq!(after.len(), 1);
            assert_eq!(after[0].get("scope"), Some(&text("inventory")));
            assert_eq!(after[0].get("owner"), Some(&text("cargo:root")));
            assert_eq!(after[0].get("key"), Some(&text("key")));
            assert_ne!(after[0].get("digest"), before[0].get("digest"));
            assert!(snapshot(&raw, "inventory_rows", &["source", "key", "kind", "name", "hash"]).is_empty());
        }
    };
}

replace_unreadable_listing_text!(s5_followup_listing_old_form_is_replaced, r#"[["a"],["skip"]]"#, false);
replace_unreadable_listing_text!(s5_followup_failed_listing_old_form_is_replaced, r#"[["a"],["skip"]]"#, true);
replace_unreadable_listing_text!(s5_followup_listing_malformed_text_is_replaced, "[", false);
replace_unreadable_listing_text!(s5_followup_failed_listing_malformed_text_is_replaced, "[", true);

macro_rules! orphan_inventory_save {
    ($name:ident, $key:expr, $failed:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let damaged = TypedValue::Blob(vec![0xff]);
            let mut orphan = row("inventory");
            orphan.insert("source".into(), damaged.clone());
            orphan.insert("key".into(), $key);
            plant_row(&raw, "inventory", orphan).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let inputs = [cjin_rows::Row::new(cjin_rows::WT, "new", "new-hash")];
            if $failed {
                store.save_failed_inventory("source", "new-key", &inputs, "failure").unwrap();
            } else {
                store.save_inventory_needing("source", "new-key", &inputs, &["new-test".into()], &[], None, &[]).unwrap();
            }
            assert!(store.unread_calls().is_empty());
            let saved = store.inventories_of("source").unwrap();
            assert_eq!(saved.iter().map(|item| item.key.as_str()).collect::<Vec<_>>(), ["new-key"]);
            let saved = saved.iter().find(|item| item.key == "new-key").unwrap();
            assert_eq!(saved.rows, inputs);
            if $failed {
                assert_eq!(saved.failure.as_deref(), Some("failure"));
            } else {
                assert_eq!(saved.tests, ["new-test"]);
            }
            let rows = raw.read(|s| s.query("inventory", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert!(rows.iter().any(|r| r.get("source") == Some(&damaged) && r.get("key") == Some(&$key)));
            store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
            let rows = raw.read(|s| s.query("inventory", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert!(rows.iter().all(|r| r.get("source") != Some(&damaged)));
        }
    };
}

orphan_inventory_save!(s5_orphan_source_needing, text("other-key"), false);
orphan_inventory_save!(s5_orphan_source_failed, text("other-key"), true);
orphan_inventory_save!(s5_orphan_both_needing, TypedValue::Blob(vec![0xfe]), false);
orphan_inventory_save!(s5_orphan_both_failed, TypedValue::Blob(vec![0xfe]), true);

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
    ($name:ident, $value:expr, $line:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            plant(&raw, "build_writes", "files", $value).unwrap();
            drop(raw);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.build_writes("unit"), Ok(None));
            assert_eq!(store.build_writes("unit"), Ok(None));
            assert_eq!(store.unread_calls().iter().map(ToString::to_string).collect::<Vec<_>>(), vec![$line]);
            store.prune(&s5_prune_b_request()).unwrap();
            assert_eq!(store.unread_calls().iter().map(ToString::to_string).collect::<Vec<_>>(), vec![$line]);
        }
    };
}
build_writes_case!(s5_d13_build_writes_blob, TypedValue::Blob(vec![0xff]),
    "the build writes of unit: a stored record cannot be read (its files cannot be read); a build record is missing, so that build is made again.");
build_writes_case!(s5_d13_build_writes_json, text("["),
    "the build writes of unit: a stored record cannot be read (its files cannot be parsed); a build record is missing, so that build is made again.");

#[test]
fn build_writes_never_saved_is_silent() {
    let (dir, _raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert_eq!(store.build_writes("never-saved"), Ok(None));
    assert!(store.unread_calls().is_empty());
}

macro_rules! save_build_writes_damage {
    ($name:ident, $damage:expr, $line:literal) => {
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
            assert_eq!(store.unread_calls().iter().map(ToString::to_string).collect::<Vec<_>>(), vec![$line]);
        }
    };
}
save_build_writes_damage!(s5_rework_save_build_writes_blob, TypedValue::Blob(vec![0xff]),
    "the build writes of unit: a stored record cannot be read (its files cannot be read); a build record is missing, so that build is made again.");
save_build_writes_damage!(s5_rework_save_build_writes_json, text("["),
    "the build writes of unit: a stored record cannot be read (its files cannot be parsed); a build record is missing, so that build is made again.");

macro_rules! prune_build_writes_damage {
    ($name:ident, $damage:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            plant(&raw, "build_writes", "files", $damage).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_build_writes("neighbor", &["kept-file".into()]).unwrap();
            store.prune(&s5_prune_b_request()).unwrap();
            let rows = snapshot(&raw, "build_writes", &["unit", "files"]);
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(rows[0].get("unit"), Some(&text("neighbor")));
            assert_eq!(rows[0].get("files"), Some(&text("[\"kept-file\"]")));
            build_named_once(&store, "the build writes of unit", "the prune removed it.");
            store.save_build_writes("unit", &["new-file".into()]).unwrap();
            assert_eq!(store.build_writes("unit"), Ok(Some(vec!["new-file".into()])));
            assert_eq!(store.build_writes("neighbor"), Ok(Some(vec!["kept-file".into()])));
            build_named_once(&store, "the build writes of unit", "the prune removed it.");
        }
    };
}
prune_build_writes_damage!(prune_build_writes_damage_blob, TypedValue::Blob(vec![0xff]));
prune_build_writes_damage!(prune_build_writes_damage_json, text("["));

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
            let id = store.save_run(&run(), &[]).unwrap();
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
    store.save_run(&run(), &[]).unwrap();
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

fn s3_serial_fixture(damage: TypedValue) -> (TempDir, Db) {
    let (dir, raw) = fixture();
    let mut bad = row("observations");
    bad.insert("id".into(), text("a-damaged"));
    bad.insert("serial".into(), damage);
    bad.insert("outcome".into(), text("error"));
    plant_row(&raw, "observations", bad).unwrap();
    let mut good = row("observations");
    good.insert("id".into(), text("z-zero"));
    good.insert("serial".into(), TypedValue::Int(0));
    good.insert("outcome".into(), text("error"));
    plant_row(&raw, "observations", good).unwrap();
    let mut output = row("outputs");
    output.insert("id".into(), text("z-zero"));
    output.insert("serial".into(), TypedValue::Int(0));
    plant_row(&raw, "outputs", output).unwrap();
    (dir, raw)
}

macro_rules! s3_serial_cases {
    ($observed:ident, $forget:ident, $clear:ident, $damage:expr) => {
        #[test]
        fn $observed() {
            let (dir, _raw) = s3_serial_fixture($damage);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let histories = store.observations_of(&["test".into()]).unwrap();
            let records = &histories[&("test".into(), "key".into())];
            assert_eq!(records.len(), 2, "{records:?}");
            assert!(records.iter().any(|record| matches!(record,
                cjin_store::Recorded::Damaged(damage) if damage.id == "a-damaged" && damage.reason == "its output cannot be read"
            )), "{records:?}");
            assert!(records.iter().any(|record| matches!(record,
                cjin_store::Recorded::Read(read) if read.id == "z-zero"
            )), "{records:?}");
        }

        #[test]
        fn $forget() {
            let (dir, raw) = s3_serial_fixture($damage);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.forget_test("test", &["key".into()], None), Ok(1));
            let rows = snapshot(&raw, "observations", &["id", "forgotten"]);
            assert!(rows.iter().any(|row| row.get("id") == Some(&text("a-damaged")) && row.get("forgotten") == Some(&TypedValue::Int(0))), "{rows:?}");
            assert!(rows.iter().any(|row| row.get("id") == Some(&text("z-zero")) && row.get("forgotten") == Some(&TypedValue::Int(1))), "{rows:?}");
        }

        #[test]
        fn $clear() {
            let (dir, raw) = s3_serial_fixture($damage);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.clear_tests(&["test".into()]), Ok(1));
            let rows = snapshot(&raw, "observations", &["id", "forgotten"]);
            assert!(rows.iter().any(|row| row.get("id") == Some(&text("a-damaged")) && row.get("forgotten") == Some(&TypedValue::Int(0))), "{rows:?}");
            assert!(rows.iter().any(|row| row.get("id") == Some(&text("z-zero")) && row.get("forgotten") == Some(&TypedValue::Int(1))), "{rows:?}");
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "test");
            assert!(unread[0].reason.contains("serial"), "{unread:?}");
        }
    };
}

s3_serial_cases!(s3_observations_text_serial, s3_forget_text_serial, s3_clear_text_serial, text("not-an-integer"));
s3_serial_cases!(s3_observations_blob_serial, s3_forget_blob_serial, s3_clear_blob_serial, TypedValue::Blob(vec![0xff]));

macro_rules! s2b_registration_case {
    ($name:ident, $table:literal, $column:literal, $keyless:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            for (test, serial) in [("bad", 1), ("good", 2)] {
                let mut registration = row("registrations");
                registration.insert("test".into(), text(test));
                plant_row(&raw, "registrations", registration).unwrap();
                let mut observation = row("observations");
                observation.insert("id".into(), text(test));
                observation.insert("test".into(), text(test));
                observation.insert("serial".into(), TypedValue::Int(serial));
                plant_row(&raw, "observations", observation).unwrap();
                for name in ["first", "second"] {
                    let direct = [("test".into(), text(test)), ("key".into(), text("key")),
                        ("kind".into(), text("file")), ("name".into(), text(name)), ("hash".into(), text("digest"))].into();
                    plant_row(&raw, "registration_rows", direct).unwrap();
                }
            }
            let mut predicates = vec![StoragePredicate::Eq(Column::new($table, "test"), text("bad"))];
            if $table == "registration_rows" {
                predicates.push(StoragePredicate::Eq(Column::new($table, "name"), text("first")));
            }
            let which = StoragePredicate::And(predicates);
            raw.write(|s| s.update($table, [($column.into(), TypedValue::Blob(vec![0xff]))].into(), &which)
                .map(|_| ()).map_err(Db::kit)).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let answer = store.registrations_of(&["bad".into(), "good".into()]).unwrap();
            assert!(!answer.by_test.get("bad").is_some_and(|keys| keys.contains_key("")));
            if !$keyless {
                assert!(!answer.by_test.get("bad").is_some_and(|keys| keys.contains_key("key")));
                assert!(answer.missing.get("bad").is_some_and(|keys| keys.contains_key("key")));
            } else if $table == "registration_rows" {
                assert!(!answer.by_test.get("bad").is_some_and(|keys| keys.contains_key("key")));
            }
            assert_eq!(answer.by_test["good"]["key"].len(), 2);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "bad");
            let field = if $column == "duration_ms" { "duration" } else { $column };
            assert!(unread[0].reason.contains(field), "{unread:?}");
        }
    };
}

s2b_registration_case!(s2b_registration_row_kind, "registration_rows", "kind", false);
s2b_registration_case!(s2b_registration_row_name, "registration_rows", "name", false);
s2b_registration_case!(s2b_registration_row_hash, "registration_rows", "hash", false);
s2b_registration_case!(s2b_registration_row_key, "registration_rows", "key", true);
s2b_registration_case!(s2b_registration_key, "registrations", "key", true);
s2b_registration_case!(s2b_registration_duration, "registrations", "duration_ms", false);

#[test]
fn s2b_registration_older_unreadable_duration_is_named() {
    let (dir, raw) = fixture();
    for (key, time) in [("old", 10), ("new", 20)] {
        let mut registration = row("registrations");
        registration.insert("key".into(), text(key));
        registration.insert("time".into(), TypedValue::Int(time));
        if key == "old" { registration.insert("duration_ms".into(), TypedValue::Blob(vec![0xff])); }
        plant_row(&raw, "registrations", registration).unwrap();
        let mut observation = row("observations");
        observation.insert("id".into(), text(key));
        observation.insert("key".into(), text(key));
        observation.insert("time".into(), TypedValue::Int(time));
        observation.insert("serial".into(), TypedValue::Int(time));
        plant_row(&raw, "observations", observation).unwrap();
        plant_row(&raw, "registration_rows", [("test".into(), text("test")), ("key".into(), text(key)),
            ("kind".into(), text("file")), ("name".into(), text("path")), ("hash".into(), text("digest"))].into()).unwrap();
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let answer = store.registrations_of(&["test".into()]).unwrap();
    assert_eq!(answer.latest_key.get("test"), Some(&Newest::Usable("new".into())));
    assert!(answer.missing.get("test").is_some_and(|keys| keys.contains_key("old")));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "test");
    assert!(unread[0].reason.contains("duration"));
}

macro_rules! s2b_pending_case {
    ($name:ident, $column:literal, $damage:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_pending("bad", "original", &[]).unwrap();
            store.save_pending("good", "intact", &[]).unwrap();
            let which = StoragePredicate::Eq(Column::new("findings", "test"), text("bad"));
            raw.write(|s| s.update("findings", [($column.into(), $damage)].into(), &which)
                .map(|_| ()).map_err(Db::kit)).unwrap();
            let before = snapshot(&raw, "findings", &["id", "kind", "test", "files", "message", "time"]);
            let answer = store.pending_of(&["bad".into(), "good".into()]).unwrap();
            assert!(!answer.contains_key("bad"));
            assert_eq!(answer.get("good"), Some(&("intact".into(), vec![])));
            assert_eq!(snapshot(&raw, "findings", &["id", "kind", "test", "files", "message", "time"]), before);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "bad");
            assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is not shown." });
            assert!(unread[0].reason.contains($column), "{unread:?}");
        }
    };
}

s2b_pending_case!(s2b_pending_files_type, "files", TypedValue::Blob(vec![0xff]));
s2b_pending_case!(s2b_pending_files_json, "files", text("["));
s2b_pending_case!(s2b_pending_message, "message", TypedValue::Blob(vec![0xff]));

#[test]
fn s2b_pending_unreadable_test_cell_is_missing_and_named() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_pending("bad", "original", &[]).unwrap();
    let which = StoragePredicate::Eq(Column::new("findings", "test"), text("bad"));
    raw.write(|s| s.update("findings", [("test".into(), TypedValue::Blob(vec![0xff]))].into(), &which)
        .map(|_| ()).map_err(Db::kit)).unwrap();
    let before = snapshot(&raw, "findings", &["id", "kind", "test", "files", "message", "time"]);
    let answer = store.pending_of(&["bad".into()]).unwrap();
    assert!(answer.is_empty());
    assert_eq!(snapshot(&raw, "findings", &["id", "kind", "test", "files", "message", "time"]), before);
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "the store's findings");
    assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is not shown." });
    assert!(unread[0].reason.contains("test"), "{unread:?}");
}

#[test]
fn s2b_findings_unreadable_time_counts_newest() {
    let (dir, raw) = fixture();
    for (id, time) in [("older", TypedValue::Int(10)), ("newer", TypedValue::Int(20)),
        ("damaged", TypedValue::Blob(vec![0xff]))] {
        let mut finding = row("findings");
        finding.insert("id".into(), text(id));
        finding.insert("message".into(), text(id));
        finding.insert("time".into(), time);
        plant_row(&raw, "findings", finding).unwrap();
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert_eq!(store.findings().unwrap(), vec![("kind".into(), "older".into()),
        ("kind".into(), "newer".into()), ("kind".into(), "damaged".into())]);
    named_once(&store, "test");
}

macro_rules! s2b_findings_case {
    ($name:ident, $column:literal) => {
        #[test]
        fn $name() {
            let (dir, raw) = fixture();
            let mut damaged = row("findings");
            damaged.insert($column.into(), TypedValue::Blob(vec![0xff]));
            plant_row(&raw, "findings", damaged).unwrap();
            let mut good = row("findings");
            good.insert("id".into(), text("good"));
            good.insert("message".into(), text("intact"));
            plant_row(&raw, "findings", good).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(store.findings().unwrap(), vec![("kind".into(), "intact".into())]);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "test");
            assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is not shown." });
            assert!(unread[0].reason.contains($column));
        }
    };
}

s2b_findings_case!(s2b_findings_kind, "kind");
s2b_findings_case!(s2b_findings_message, "message");

fn s5_prune_b_insert(raw: &Db, table: &str, cells: &[(&str, TypedValue)]) {
    let values: Values = cells.iter().map(|(name, value)| ((*name).into(), value.clone())).collect();
    plant_row(raw, table, values.clone()).unwrap();
    let columns: Vec<_> = cells.iter().map(|(name, _)| *name).collect();
    assert!(snapshot(raw, table, &columns).contains(&values), "{table}: {values:?}");
}

fn s5_prune_b_value(value: &str) -> TypedValue {
    match value {
        "NULL" => TypedValue::Null,
        "X'FF'" => TypedValue::Blob(vec![0xff]),
        "'['" => text("["),
        "'bad'" => text("bad"),
        "123" => TypedValue::Int(123),
        "1.5" => TypedValue::Float(1.5),
        _ => panic!("unknown fixture value: {value}"),
    }
}

fn s5_prune_b_request() -> Prune {
    Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }
}

fn s5_prune_b_cursor(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("prune_cursor", None)));
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let mut receipt = proof("absent");
    receipt.tests.clear();
    let receipts: Vec<_> = ["oldest", "newer", "newest"].into_iter().map(|code| {
        receipt.code = code.into();
        store.save_receipt(&receipt).unwrap()
    }).collect();
    s5_prune_b_insert(&raw, "prune_cursor", &[("slot", TypedValue::Int(1)), ("cursor", s5_prune_b_value(value))]);
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text("restart-sentinel")), ("members", text("[]"))]);
    store.prune(&s5_prune_b_request()).unwrap();
    assert!(store.receipt(&receipts[0]).unwrap().is_none());
    for id in &receipts[1..] {
        assert!(store.receipt(id).unwrap().is_some());
    }
    let sets = snapshot(&raw, "input_sets", &["digest"]);
    assert!(!sets.iter().any(|row| row.get("digest") == Some(&text("restart-sentinel"))), "{sets:?}");
    let cursors = snapshot(&raw, "prune_cursor", &["cursor"]);
    for row in cursors {
        let Some(TypedValue::Text(value)) = row.get("cursor") else { panic!("{row:?}") };
        assert!(serde_json::from_str::<Vec<String>>(value).is_ok(), "{value}");
    }
    let unread = store.unread_calls();
    let cursor: Vec<_> = unread.iter().filter(|item| item.name == "the store's prune position").collect();
    assert_eq!(cursor.len(), 1, "{unread:?}");
    assert_eq!(cursor[0].kind, UnreadKind::StoredRecord { meaning: "the prune starts again from the beginning." });
    assert!(!cursor[0].reason.is_empty());
    assert_eq!(cursor[0].to_string(), format!(
        "the store's prune position: a stored record cannot be read ({}); the prune starts again from the beginning.",
        cursor[0].reason
    ));
}

macro_rules! s5_prune_b_cursor_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_cursor($value); })+
    };
}

s5_prune_b_cursor_cases!(
    s5_prune_b_cursor_null: "NULL",
    s5_prune_b_cursor_blob: "X'FF'",
    s5_prune_b_cursor_unparseable: "'['",
);

fn s5_prune_b_blocks(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_blocks", None)));
    s5_prune_b_insert(&raw, "input_blocks", &[("id", s5_prune_b_value(value)), ("data", text("damaged"))]);
    s5_prune_b_insert(&raw, "input_blocks", &[("id", TypedValue::Int(0)), ("data", text("readable"))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    let blocks = snapshot(&raw, "input_blocks", &["id", "data"]);
    assert_eq!(blocks.len(), 1, "{blocks:?}");
    assert_eq!(blocks[0].get("data"), Some(&text("damaged")));
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("id")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_blocks_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_blocks($value); })+
    };
}

s5_prune_b_blocks_cases!(
    s5_prune_b_blocks_null: "NULL",
    s5_prune_b_blocks_blob: "X'FF'",
    s5_prune_b_blocks_text: "'bad'",
);

fn s5_prune_b_build_time(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("crate_builds", Some("time"))));
    for (artifact, time) in [("damaged", s5_prune_b_value(value)), ("recent", text("9999-12-31T00:00:00Z"))] {
        s5_prune_b_insert(&raw, "crate_builds", &[("unit", text("unit")), ("artifact", text(artifact)), ("reads", text("[]")), ("time", time)]);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    let builds = snapshot(&raw, "crate_builds", &["unit", "artifact", "time"]);
    assert_eq!(builds.len(), 1, "{builds:?}");
    assert_eq!(builds[0].get("artifact"), Some(&text("recent")));
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.name == "the build of unit").collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert!(found[0].reason.contains("time"), "{unread:?}");
}

macro_rules! s5_prune_b_build_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_build_time($value); })+
    };
}

s5_prune_b_build_cases!(
    s5_prune_b_build_null: "NULL",
    s5_prune_b_build_integer: "123",
    s5_prune_b_build_blob: "X'FF'",
);

fn s5_prune_b_unlinked_set(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_sets", None)));
    s5_prune_b_insert(&raw, "input_sets", &[("digest", s5_prune_b_value(value)), ("members", text("[]"))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_sets", &["digest", "members"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("digest")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_set_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_unlinked_set($value); })+
    };
}

s5_prune_b_set_cases!(
    s5_prune_b_unlinked_set_null: "NULL",
    s5_prune_b_unlinked_set_blob: "X'FF'",
);

fn s5_prune_b_row_position(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_rows", None)));
    for (position, name) in [(s5_prune_b_value(value), "damaged"), (TypedValue::Int(0), "readable")] {
        s5_prune_b_insert(&raw, "input_rows", &[("position", position), ("kind", text("file")), ("name", text(name)), ("hash", text("hash"))]);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_rows", &["position", "name"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("position")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_row_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_row_position($value); })+
    };
}

s5_prune_b_row_cases!(
    s5_prune_b_row_null: "NULL",
    s5_prune_b_row_blob: "X'FF'",
);

fn s5_prune_b_link(column: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_links", None)));
    let digest = cjin_rows::program_hash(b"[]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", text("[]"))]);
    let mut link: Values = [("scope", text("group")), ("owner", text("group-name")), ("key", text("group-key")), ("digest", text(&digest))]
        .into_iter().map(|(name, value)| (name.into(), value)).collect();
    link.insert(column.into(), TypedValue::Null);
    let cells: Vec<_> = link.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    s5_prune_b_insert(&raw, "input_links", &cells);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_links", &["scope", "owner", "key", "digest"]).is_empty());
    assert!(snapshot(&raw, "input_sets", &["digest"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains(column)).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_link_cases {
    ($($name:ident: $column:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_link($column); })+
    };
}

s5_prune_b_link_cases!(
    s5_prune_b_rework_link_digest: "digest",
    s5_prune_b_rework_link_owner: "owner",
    s5_prune_b_rework_link_key: "key",
    s5_prune_b_rework_link_scope: "scope",
);

#[test]
fn s5_prune_b_rework_member_position_keeps_linked_member() {
    let (dir, raw) = fixture_with_relaxed(Some(("input_members", None)));
    let digest = cjin_rows::program_hash(b"[]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", text("[]"))]);
    s5_prune_b_insert(&raw, "input_links", &[("scope", text("test")), ("owner", text("owner")), ("key", text("key")), ("digest", text(&digest))]);
    s5_prune_b_insert(&raw, "input_members", &[("digest", text(&digest)), ("position", TypedValue::Null)]);
    s5_prune_b_insert(&raw, "input_rows", &[("position", TypedValue::Int(5)), ("kind", text("file")), ("name", text("possibly-held")), ("hash", text("hash"))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    let rows = snapshot(&raw, "input_rows", &["position", "name"]);
    assert!(rows.is_empty(), "{rows:?}");
    let members = snapshot(&raw, "input_members", &["digest", "position"]);
    assert_eq!(members.len(), 1, "{members:?}");
    assert_eq!(members[0].get("position"), Some(&TypedValue::Null));
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("position")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].name, "owner");
}

fn s5_prune_b_keys(table: &str, cells: &[(&str, TypedValue)], column: &str) {
    let (dir, raw) = fixture_with_relaxed(Some((table, None)));
    s5_prune_b_insert(&raw, table, cells);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    let rows = snapshot(&raw, table, &[column]);
    if matches!(table, "groups" | "row_hashes" | "test_programs") {
        assert!(rows.is_empty(), "{table}: {rows:?}");
    } else {
        assert_eq!(rows.len(), 1, "{table}: {rows:?}");
        assert_eq!(rows[0].get(column), Some(&TypedValue::Null));
    }
    let unread = store.unread_calls();
    assert_eq!(unread.iter().filter(|item| item.reason.contains(column)).count(), 1, "{table}: {unread:?}");
}

macro_rules! s5_prune_b_key_cases {
    ($($name:ident: $table:literal, $cells:expr, $column:literal);+ $(;)?) => {
        $(#[test] fn $name() { s5_prune_b_keys($table, &$cells, $column); })+
    };
}

s5_prune_b_key_cases!(
    s5_prune_b_rework_group_key: "groups", [("name", TypedValue::Null), ("hash", text("hash")), ("kind", text("file")), ("member", text("member")), ("member_hash", text("hash"))], "name";
    s5_prune_b_rework_row_hash_key: "row_hashes", [("kind", text("file")), ("name", TypedValue::Null), ("hash", text("hash"))], "name";
    s5_prune_b_rework_program_key: "test_programs", [("test", TypedValue::Null), ("program", text("program"))], "test";
    s5_prune_b_registration_key: "registrations", [("test", TypedValue::Null), ("key", text("key")), ("duration_ms", TypedValue::Int(1)), ("platform", text("platform")), ("time", TypedValue::Int(10))], "test";
);

fn s5_prune_b_scope(column: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("receipt_states", None)));
    let mut cells: Values = [("id", text("damaged")), ("node", text("node")), ("level", text("zut")), ("files", text("[]")),
        ("outside", text("[]")), ("sequence", TypedValue::Int(1)), ("complete", TypedValue::Int(1))]
        .into_iter().map(|(name, value)| (name.into(), value)).collect();
    cells.insert(column.into(), TypedValue::Null);
    let cells: Vec<_> = cells.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    s5_prune_b_insert(&raw, "receipt_states", &cells);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert_eq!(snapshot(&raw, "receipt_states", &["id"]).len(), 1);
    let unread = store.unread_calls();
    assert_eq!(unread.iter().filter(|item| item.reason.contains(column)).count(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_scope_cases {
    ($($name:ident: $column:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_scope($column); })+
    };
}

s5_prune_b_scope_cases!(s5_prune_b_scope_node: "node", s5_prune_b_scope_level: "level");

fn s5_prune_b_history(column: &str, value: &str, kept: bool) {
    let (dir, raw) = fixture_with_relaxed(Some(("findings", None)));
    let mut cells = row("findings");
    cells.insert("id".into(), text("old-event"));
    cells.insert("kind".into(), text("event"));
    cells.insert(column.into(), s5_prune_b_value(value));
    let cells: Vec<_> = cells.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    s5_prune_b_insert(&raw, "findings", &cells);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.start_call(&CallStart { pid: 1, started_ms: 1000, folder: dir.path().join("work"), commit: None, kind: CallKind::Prove }).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    let rows = snapshot(&raw, "findings", &["id", "time", "kind"]);
    assert_eq!(rows.len(), usize::from(kept), "{column}: {rows:?}");
    let unread = store.unread_calls();
    assert_eq!(unread.iter().filter(|item| item.reason.contains(column)).count(), 1, "{unread:?}");
}

macro_rules! s5_prune_b_history_cases {
    ($($name:ident: $column:literal, $value:literal, $kept:literal);+ $(;)?) => {
        $(#[test] fn $name() { s5_prune_b_history($column, $value, $kept); })+
    };
}

s5_prune_b_history_cases!(
    s5_prune_b_event_id_null: "id", "NULL", false;
    s5_prune_b_event_id_blob: "id", "X'FF'", false;
    s5_prune_b_event_kind_blob: "kind", "X'FF'", false;
    s5_prune_b_event_time_null: "time", "NULL", true;
    s5_prune_b_event_time_blob: "time", "X'FF'", true;
);

#[test]
fn s5_prune_b_oldest_invocation_id_is_named_and_kept() {
    let (dir, raw) = fixture_with_relaxed(Some(("invocations", None)));
    s5_prune_b_insert(&raw, "invocations", &[("id", TypedValue::Null), ("caller", text("caller")),
        ("kind", text("kind")), ("reason", text("reason")), ("picked", TypedValue::Int(0)),
        ("answered", TypedValue::Int(0)), ("ran", TypedValue::Int(0)), ("refused", TypedValue::Int(0)), ("seconds", TypedValue::Int(0))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert_eq!(snapshot(&raw, "invocations", &["id"]).len(), 1);
    let unread = store.unread_calls();
    assert_eq!(unread.iter().filter(|item| item.reason.contains("id")).count(), 1, "{unread:?}");
}

#[test]
fn s5_prune_b_unlinked_old_startup_group_is_removed_and_named() {
    let (dir, raw) = fixture();
    let digest = cjin_rows::program_hash(b"[]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", text("[]"))]);
    s5_prune_b_insert(&raw, "input_links", &[("scope", text("group")), ("owner", text("cargo:startup")), ("key", text("hash")), ("digest", text(&digest))]);
    s5_prune_b_insert(&raw, "groups", &[("name", text("cargo:startup")), ("hash", text("hash")), ("kind", text("file")), ("member", text("path")), ("member_hash", text("digest"))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_sets", &["digest"]).is_empty());
    assert!(snapshot(&raw, "input_links", &["owner"]).is_empty());
    assert!(snapshot(&raw, "groups", &["name"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.name == "the startup inputs of cargo").collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].kind, UnreadKind::InputRecord);
}

fn s5_prune_b_rework_member(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_members", None)));
    let digest = cjin_rows::program_hash(b"[7]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", text("[7]"))]);
    s5_prune_b_insert(&raw, "input_links", &[("scope", text("test")), ("owner", text("owner")), ("key", text("key")), ("digest", text(&digest))]);
    for position in [TypedValue::Int(7), s5_prune_b_value(value)] {
        s5_prune_b_insert(&raw, "input_members", &[("digest", text(&digest)), ("position", position)]);
    }
    for (position, name) in [(7, "held"), (5, "orphan")] {
        s5_prune_b_insert(&raw, "input_rows", &[("position", TypedValue::Int(position)), ("kind", text("file")), ("name", text(name)), ("hash", text("hash"))]);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    let rows = snapshot(&raw, "input_rows", &["position", "name"]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].get("name"), Some(&text("held")));
    let members = snapshot(&raw, "input_members", &["digest", "position"]);
    assert_eq!(members.len(), 2, "{members:?}");
    assert!(members.iter().any(|member| member.get("position") == Some(&TypedValue::Int(7))));
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("position")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].name, "owner");
    assert_eq!(found[0].kind, UnreadKind::InputRecord);
}

macro_rules! s5_prune_b_rework_member_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_rework_member($value); })+
    };
}

s5_prune_b_rework_member_cases!(
    s5_prune_b_rework_member_null: "NULL",
    s5_prune_b_rework_member_fraction: "1.5",
);

fn s5_prune_b_rework_link(value: &str) {
    let (dir, raw) = fixture_with_relaxed(Some(("input_links", Some("digest"))));
    let digest = cjin_rows::program_hash(b"[]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", text("[]"))]);
    s5_prune_b_insert(&raw, "input_links", &[("scope", text("test")), ("owner", text("owner")),
        ("key", text("key")), ("digest", s5_prune_b_value(value))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_links", &["scope"]).is_empty());
    assert!(snapshot(&raw, "input_sets", &["digest"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("digest")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].name, "owner");
}

macro_rules! s5_prune_b_rework_link_cases {
    ($($name:ident: $value:literal),+ $(,)?) => {
        $(#[test] fn $name() { s5_prune_b_rework_link($value); })+
    };
}

s5_prune_b_rework_link_cases!(
    s5_prune_b_rework_link_null: "NULL",
    s5_prune_b_rework_link_fraction: "1.5",
);

fn s5_prune_b_rework_set(linked: bool) {
    let (dir, raw) = fixture();
    let digest = cjin_rows::program_hash(b"[]");
    s5_prune_b_insert(&raw, "input_sets", &[("digest", text(&digest)), ("members", TypedValue::Blob(vec![0xff]))]);
    if linked {
        s5_prune_b_insert(&raw, "input_links", &[("scope", text("test")), ("owner", text("owner")), ("key", text("key")), ("digest", text(&digest))]);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert_eq!(snapshot(&raw, "input_sets", &["digest"]).len(), usize::from(linked));
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("members")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].name, if linked { "owner" } else { "the store's input sets" });
    assert_eq!(found[0].kind, UnreadKind::InputRecord);
}

#[test]
fn s5_prune_b_rework_set_linked() { s5_prune_b_rework_set(true); }

#[test]
fn s5_prune_b_rework_set_unlinked() { s5_prune_b_rework_set(false); }

#[test]
fn s5_prune_b_rework_history_unparseable_invocation() {
    let (dir, raw) = fixture();
    s5_prune_b_insert(&raw, "invocations", &[("id", text("not-hex")), ("caller", text("caller")),
        ("kind", text("kind")), ("reason", text("reason")), ("picked", TypedValue::Int(0)),
        ("answered", TypedValue::Int(0)), ("ran", TypedValue::Int(0)), ("refused", TypedValue::Int(0)), ("seconds", TypedValue::Int(0))]);
    let mut finding = row("findings");
    finding.insert("id".into(), text("old-event"));
    finding.insert("kind".into(), text("event"));
    let cells: Vec<_> = finding.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    s5_prune_b_insert(&raw, "findings", &cells);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.start_call(&CallStart { pid: 1, started_ms: 1000, folder: dir.path().join("work"), commit: None, kind: CallKind::Prove }).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "findings", &["id"]).is_empty());
    assert_eq!(snapshot(&raw, "invocations", &["id"]).len(), 1);
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.name == "the store's calls").collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert!(found[0].reason.contains("id"));
}

fn s5_prune_b_rework_empty(table: &str) {
    let (dir, raw) = fixture_with_relaxed(Some((table, None)));
    if table == "input_rows" {
        s5_prune_b_insert(&raw, "input_rows", &[("position", TypedValue::Null), ("kind", text("file")), ("name", text("damaged")), ("hash", text("hash"))]);
    } else {
        s5_prune_b_insert(&raw, "input_sets", &[("digest", TypedValue::Null), ("members", text("[]"))]);
    }
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, table, &[if table == "input_rows" { "position" } else { "digest" }]).is_empty());
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
}

#[test]
fn s5_prune_b_rework_empty_member_predicate() { s5_prune_b_rework_empty("input_rows"); }

#[test]
fn s5_prune_b_rework_empty_link_predicate() { s5_prune_b_rework_empty("input_sets"); }

#[test]
fn ff_reads_receipt_with_non_text_state_id_is_missing_and_named() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let receipt = proof("absent");
    store.save_receipt(&receipt).unwrap();
    let which = StoragePredicate::Eq(Column::new("receipt_states", "id"), text(&receipt.id()));
    raw.write(|s| s.update("receipt_states", [("id".into(), TypedValue::Blob(vec![0xff]))].into(), &which)
        .map(|_| ()).map_err(Db::kit)).unwrap();
    let states = snapshot(&raw, "receipt_states", &["id", "node", "level"]);
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].get("id"), Some(&TypedValue::Blob(vec![0xff])));
    for _ in 0..2 {
        assert_eq!(store.receipt(&receipt.id()), Ok(None));
    }
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "repo zut code");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert!(unread[0].reason.contains("id"), "{unread:?}");
}

#[test]
fn ff_reads_receipt_for_names_text_sequence_before_readable_receipt() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let damaged = proof("damaged-result");
    let readable = proof("readable-result");
    store.save_receipt(&damaged).unwrap();
    store.save_receipt(&readable).unwrap();
    let which = StoragePredicate::Eq(Column::new("receipts", "id"), text(&damaged.id()));
    raw.write(|s| s.update("receipts", [("sequence".into(), text("not-an-integer"))].into(), &which)
        .map(|_| ()).map_err(Db::kit)).unwrap();
    for _ in 0..2 {
        assert_eq!(store.receipt_for("repo", "zut", "code"), Ok(None));
    }
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "repo zut code");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert!(unread[0].reason.contains("sequence"), "{unread:?}");
}

macro_rules! ff_reads_serial_case {
    ($name:ident, $damage:expr, $operation:expr) => {
        #[test]
        fn $name() {
            let (dir, raw) = s3_serial_fixture($damage);
            let columns = &["id", "test", "key", "outcome", "forgotten", "time", "caller", "versions", "build", "reason", "serial"];
            let before = snapshot(&raw, "observations", columns);
            let damaged = before.iter().find(|row| row.get("id") == Some(&text("a-damaged"))).unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            assert_eq!(($operation)(&store), Ok(1));
            assert_eq!(($operation)(&store), Ok(0));
            let after = snapshot(&raw, "observations", columns);
            assert!(after.contains(damaged), "{after:?}");
            assert!(after.iter().any(|row| row.get("id") == Some(&text("z-zero")) && row.get("forgotten") == Some(&TypedValue::Int(1))), "{after:?}");
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{unread:?}");
            assert_eq!(unread[0].name, "test");
            assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is left as it is." });
            assert!(unread[0].reason.contains("serial"), "{unread:?}");
        }
    };
}

ff_reads_serial_case!(ff_reads_forget_text_serial, text("not-an-integer"), |store: &cjin_store_db::Database| store.forget_test("test", &["key".into()], None));
ff_reads_serial_case!(ff_reads_clear_text_serial, text("not-an-integer"), |store: &cjin_store_db::Database| store.clear_tests(&["test".into()]));
ff_reads_serial_case!(ff_reads_forget_blob_serial, TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database| store.forget_test("test", &["key".into()], None));
ff_reads_serial_case!(ff_reads_clear_blob_serial, TypedValue::Blob(vec![0xff]), |store: &cjin_store_db::Database| store.clear_tests(&["test".into()]));

#[test]
fn ff_prune_removes_unlinked_scope_damaged_link() {
    let (dir, raw) = fixture_with_relaxed(Some(("input_links", None)));
    s5_prune_b_insert(&raw, "input_links", &[("scope", TypedValue::Null), ("owner", text("owner")), ("key", text("key")), ("digest", text("no-such-set"))]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "input_links", &["scope", "owner", "key", "digest"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.reason.contains("scope")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].name, "the store's input sets");
    assert_eq!(found[0].kind, UnreadKind::InputRecord);
}

#[test]
fn ff_prune_removes_damaged_program_before_relearning() {
    let (dir, raw) = fixture_with_relaxed(Some(("test_programs", None)));
    s5_prune_b_insert(&raw, "test_programs", &[("test", text("test")), ("program", TypedValue::Null)]);
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&s5_prune_b_request()).unwrap();
    assert!(snapshot(&raw, "test_programs", &["test", "program"]).is_empty());
    let unread = store.unread_calls();
    let found: Vec<_> = unread.iter().filter(|item| item.name == "test" && item.reason.contains("program")).collect();
    assert_eq!(found.len(), 1, "{unread:?}");
    assert_eq!(found[0].kind, UnreadKind::StoredRecord { meaning: "the prune removed it." });
    store.learn_program("test", "program").unwrap();
    assert_eq!(store.programs("test").unwrap(), ["program".into()].into());
    assert_eq!(snapshot(&raw, "test_programs", &["test", "program"]).len(), 1);
}

#[test]
fn ff_readers_reach_set_with_no_readable_listed_position() {
    let (dir, raw) = fixture_with_relaxed(Some(("input_rows", None)));
    s5_prune_b_insert(&raw, "input_rows", &[("position", text("bad")), ("kind", text("wt")), ("name", text("a.rs")), ("hash", text("h"))]);
    let digest = followup_set(&raw, "[4]", &[4]);
    followup_link(&raw, "test", "owner", text("key"), &digest);
    followup_registration(&raw, "owner", "key");
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for _ in 0..2 {
        assert!(store.readers(cjin_rows::WT, "a.rs").unwrap().contains(&("owner".into(), "key".into())));
        let unread = store.unread_calls();
        assert_eq!(unread.len(), 2, "{unread:?}");
        for reason in ["its members cannot be read", "its position cannot be read"] {
            let found: Vec<_> = unread.iter().filter(|item| item.reason == reason).collect();
            assert_eq!(found.len(), 1, "{unread:?}");
            assert_eq!(found[0].name, "owner");
            assert_eq!(found[0].kind, UnreadKind::InputRecord);
        }
    }
}

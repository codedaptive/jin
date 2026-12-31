use ccsrv_db::{
    persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{History, Newest, Observations, Paths, RegistrationIndex, SavedRun, Unread, UnreadKind};
use cjin_store_db::{open_store, store_path};
use std::collections::BTreeSet;
use tempfile::TempDir;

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
        table("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], &["scope", "owner", "key"]),
        table("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]),
        table("registrations", vec![C::text("test"), C::text("key"), C::int("duration_ms").nullable(), C::text("platform"), C::int("time")], &["test", "key"]),
    ];
    let raw = Db::open(&store_path(dir.path(), "proof"), &SchemaDeclaration::new("ccjin", 22, tables), OpenMode::Write, &cjin_store_db::db_options().unwrap()).unwrap();
    (dir, raw)
}

fn insert(raw: &Db, table: &str, cells: &[(&str, TypedValue)]) {
    raw.write(|s| s.insert(table, cells.iter().map(|(k, v)| ((*k).into(), v.clone())).collect()).map(|_| ()).map_err(Db::kit)).unwrap();
}

fn damage(raw: &Db, table: &str, column: &str, identity: &[(&str, &str)]) {
    let predicate = StoragePredicate::And(identity.iter().map(|(key, value)| {
        StoragePredicate::Eq(Column::new(table, *key), text(value))
    }).collect());
    let changed = raw.write(|s| s.update(table, [(column.into(), TypedValue::Blob(vec![0xff]))].into(), &predicate).map_err(Db::kit)).unwrap();
    assert_eq!(changed, 1);
}

fn run<'a>(test: &'a str, key: &'a str, rows: &'a [cjin_rows::Row]) -> SavedRun<'a> {
    SavedRun { test, key, rows, duration_ms: Some(1), platform: "p", outcome: "pass", reason: None, output: "", caller: "caller", group: None }
}

#[test]
fn s1b_rows_of_skips_link_with_no_readable_owner_or_key() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    insert(&raw, "input_links", &[
        ("scope", text("test")), ("owner", TypedValue::Blob(vec![0xff])),
        ("key", TypedValue::Blob(vec![0xff])), ("digest", text("unlinked")),
    ]);
    assert!(store.rows_of("wanted", "key").unwrap().is_empty());
    assert!(store.unread_calls().is_empty());
}

#[test]
fn s1b_latest_keys_skips_ownerless_registration_and_unrelated_link() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("wanted", "key", &[]), &[]).unwrap();
    insert(&raw, "registrations", &[
        ("test", TypedValue::Blob(vec![0xff])), ("key", text("key")),
        ("duration_ms", TypedValue::Int(1)), ("platform", text("p")),
        ("time", TypedValue::Int(8_000_000_000_000_000_000)),
    ]);
    insert(&raw, "input_links", &[
        ("scope", text("test")), ("owner", TypedValue::Blob(vec![0xfe])),
        ("key", text("unrelated-key")), ("digest", text("unrelated-digest")),
    ]);
    let latest = store.latest_keys(&["wanted".into()]).unwrap();
    assert_eq!(latest.get("wanted"), Some(&Newest::Usable("key".into())));
    assert!(store.unread_calls().is_empty());
}

#[test]
fn s1b_tests_for_paths_names_damaged_link_but_not_unrelated_set() {
    let (dir, raw) = fixture();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "src/a.rs", "hash")];
    store.save_runs(&[run("wanted", "good", &rows), run("wanted", "damaged", &rows)], &[]).unwrap();
    damage(&raw, "input_links", "digest", &[("scope", "test"), ("owner", "wanted"), ("key", "damaged")]);
    insert(&raw, "input_sets", &[("digest", TypedValue::Blob(vec![0xfe])), ("members", text("[]"))]);
    let found = store.tests_for_paths("src/a.rs", Some("hash")).unwrap();
    assert_eq!(found, BTreeSet::from([("wanted".into(), "damaged".into()), ("wanted".into(), "good".into())]));
    assert_eq!(store.tests_for_paths("src/other.rs", None).unwrap(), BTreeSet::from([("wanted".into(), "damaged".into())]));
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord,
        name: "wanted".into(),
        reason: "its digest cannot be read".into(),
    }]);
}

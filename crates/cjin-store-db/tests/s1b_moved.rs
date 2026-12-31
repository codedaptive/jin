use ccsrv_db::{
    persistence_kit::{ColumnDeclaration as C, SchemaDeclaration, TableDeclaration, TypedValue::{self, Int}},
    Db, OpenMode,
};
use cjin_rows::program_hash;
use cjin_store::{History, Newest, Paths, RegistrationIndex, UnreadKind};
use cjin_store_db::{open_store, store_path};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn values(text: &[(&str, &str)], ints: &[(&str, i64)]) -> BTreeMap<String, TypedValue> {
    let mut row = BTreeMap::new();
    for (c, v) in text {
        row.insert(c.to_string(), TypedValue::Text(v.to_string()));
    }
    for (c, v) in ints {
        row.insert(c.to_string(), TypedValue::Int(*v));
    }
    row
}

fn raw(dir: &Path, name: &str) -> Db {
    let table = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|s| s.to_string()).collect())
    };
    let tables = vec![
        table("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], &["position"]),
        table("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]),
        table("input_members", vec![C::text("digest"), C::int("position")], &["digest", "position"]),
        table("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], &["scope", "owner", "key"]),
        table("registrations", vec![C::text("test"), C::text("key"), C::int("duration_ms").nullable(), C::text("platform"), C::int("time")], &["test", "key"]),
        table("observations", vec![C::text("id"), C::text("test"), C::text("key"), C::text("outcome"), C::int("forgotten"), C::int("time"), C::text("caller"), C::int("versions"), C::text("build").nullable(), C::text("reason").nullable(), C::int("duration_ms").nullable(), C::int("serial")], &["id"]),
    ];
    Db::open(&store_path(dir, name), &SchemaDeclaration::new("ccjin", 22, tables), OpenMode::Write, &cjin_store_db::db_options().unwrap()).unwrap()
}

#[test]
fn s1b_registrations_of_names_only_links_with_a_readable_prefix() {
    for column in ["scope", "owner", "key"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "links", "links", OpenMode::Write).unwrap();
        let digest = program_hash(b"[3]");
        raw(dir.path(), "links").write(|store| {
            store.insert("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])).map_err(Db::kit)?;
            store.insert("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])).map_err(Db::kit)?;
            store.insert("input_members", values(&[("digest", &digest)], &[("position", 3)])).map_err(Db::kit)?;
            for owner in ["t", "u"] {
                store.insert("input_links", values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", &digest)], &[])).map_err(Db::kit)?;
            }
            let mut link = values(&[("scope", "test"), ("owner", "t"), ("key", "lost"), ("digest", &digest)], &[]);
            link.insert(column.into(), TypedValue::Blob(vec![0xff]));
            store.insert("input_links", link).map_err(Db::kit)?;
            store.insert("registrations", values(&[("test", "t"), ("key", "lost"), ("platform", "p")],
                &[("duration_ms", 1), ("time", 1)])).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        db.registrations_of(&["t".into(), "u".into()]).unwrap();
        db.registrations_of(&["u".into(), "t".into()]).unwrap();
        let unread = db.unread_calls();
        if column == "key" {
            assert_eq!(unread.len(), 1, "{column}: {unread:?}");
            assert_eq!(unread[0].name, "t", "{column}");
            assert_eq!(unread[0].reason, format!("its {column} cannot be read"), "{column}");
        } else {
            assert!(unread.is_empty(), "{column}: {unread:?}");
        }
    }
}

#[test]
fn latest_keys_does_not_match_an_unreadable_registration_key_to_empty() {
    for (label, damaged_time, expected) in [
        ("older", Int(10), Newest::Usable("k".into())),
        ("equal", Int(20), Newest::Unusable("k".into())),
        ("newer", Int(30), Newest::Unusable("k".into())),
        ("unreadable", TypedValue::Blob(vec![0xff]), Newest::Unusable("k".into())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "latest", "latest", OpenMode::Write).unwrap();
        let digest = program_hash(b"[]");
        raw(dir.path(), "latest").write(|store| {
            store.insert("input_sets", values(&[("digest", &digest), ("members", "[]")], &[])).map_err(Db::kit)?;
            for (owner, key) in [("t", "k"), ("u", "other")] {
                store.insert("input_links", values(&[("scope", "test"), ("owner", owner), ("key", key), ("digest", &digest)], &[])).map_err(Db::kit)?;
            }
            for (id, test, key, time, serial) in [("one", "t", "k", 20, 1), ("two", "t", "", 30, 2), ("three", "u", "other", 40, 3)] {
                store.insert("observations", values(&[("id", id), ("test", test), ("key", key), ("outcome", "pass"), ("caller", "t")],
                    &[("forgotten", 0), ("time", time), ("versions", 0), ("serial", serial)])).map_err(Db::kit)?;
            }
            for (test, key) in [("t", "k"), ("u", "other")] {
                store.insert("registrations", values(&[("test", test), ("key", key), ("platform", "p")],
                    &[("duration_ms", 1), ("time", 1)])).map_err(Db::kit)?;
            }
            let mut broken = values(&[("test", "t"), ("platform", "p")], &[("duration_ms", 1)]);
            broken.insert("key".into(), TypedValue::Blob(vec![0xff]));
            broken.insert("time".into(), damaged_time);
            store.insert("registrations", broken).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        let actual = db.latest_keys(&["t".into(), "u".into()]).unwrap();
        assert_eq!(actual.get("t"), Some(&expected), "{label}");
        assert_eq!(actual.get("u"), Some(&Newest::Usable("other".into())), "{label}");
        let unread = db.unread_calls();
        if label == "older" {
            assert!(unread.is_empty(), "{label}: {unread:?}");
        } else {
            assert_eq!(unread.len(), 1, "{label}: {unread:?}");
            assert_eq!(unread[0].name, "t", "{label}");
            assert!(unread[0].reason.contains("key"), "{label}: {unread:?}");
        }
    }
}

#[test]
fn s1b_latest_keys_treats_damaged_links_as_missing_without_naming_outside_prefix() {
    for column in ["scope", "owner", "key"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "selected", "selected", OpenMode::Write).unwrap();
        let digest = program_hash(b"[3]");
        raw(dir.path(), "selected").write(|store| {
            store.insert("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])).map_err(Db::kit)?;
            store.insert("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])).map_err(Db::kit)?;
            store.insert("input_members", values(&[("digest", &digest)], &[("position", 3)])).map_err(Db::kit)?;
            for (id, test, key, serial) in [("one", "t", "k", 1), ("two", "u", "q", 2)] {
                store.insert("observations", values(&[("id", id), ("test", test), ("key", key), ("outcome", "pass"), ("caller", "t")],
                    &[("forgotten", 0), ("time", 20), ("versions", 0), ("serial", serial)])).map_err(Db::kit)?;
                store.insert("registrations", values(&[("test", test), ("key", key), ("platform", "p")],
                    &[("duration_ms", 1), ("time", 20)])).map_err(Db::kit)?;
            }
            for (owner, key) in [("t", "z"), ("u", "q")] {
                store.insert("input_links", values(&[("scope", "test"), ("owner", owner), ("key", key), ("digest", &digest)], &[])).map_err(Db::kit)?;
            }
            let mut link = values(&[("scope", "test"), ("owner", "t"), ("key", "k"), ("digest", &digest)], &[]);
            link.insert(column.into(), TypedValue::Blob(vec![0xff]));
            store.insert("input_links", link).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        let latest = db.latest_keys(&["t".into(), "u".into()]).unwrap();
        assert_eq!(latest.get("t"), Some(&Newest::Unusable("k".into())), "{column}");
        assert_eq!(latest.get("u"), Some(&Newest::Usable("q".into())), "{column}");
        let unread = db.unread_calls();
        if column == "key" {
            assert_eq!(unread.len(), 1, "{column}: {unread:?}");
            assert_eq!(unread[0].name, "t", "{column}");
            assert_eq!(unread[0].reason, format!("its {column} cannot be read"), "{column}");
        } else {
            assert!(unread.is_empty(), "{column}: {unread:?}");
        }
    }
}

#[test]
fn tests_for_paths_does_not_turn_damaged_members_or_positions_into_holders() {
    for case in ["member digest", "negative position"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "paths", "paths", OpenMode::Write).unwrap();
        let good = program_hash(b"[4]");
        raw(dir.path(), "paths").write(|store| {
            for (position, name) in [(4, "a.rs"), (if case == "member digest" { 3 } else { -1 }, "a.rs")] {
                store.insert("input_rows", values(&[("kind", "wt"), ("name", name), ("hash", "h")], &[("position", position)])).map_err(Db::kit)?;
            }
            store.insert("input_sets", values(&[("digest", &good), ("members", "[4]")], &[])).map_err(Db::kit)?;
            store.insert("input_members", values(&[("digest", &good)], &[("position", 4)])).map_err(Db::kit)?;
            let mut member = values(&[], &[("position", if case == "member digest" { 3 } else { -1 })]);
            member.insert("digest".into(), if case == "member digest" { TypedValue::Blob(vec![0xff]) } else { TypedValue::Text("orphan".into()) });
            store.insert("input_members", member).map_err(Db::kit)?;
            for (owner, digest) in [("u", good.as_str()), ("t", if case == "member digest" { "" } else { "orphan" })] {
                store.insert("input_links", values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", digest)], &[])).map_err(Db::kit)?;
            }
            Ok(())
        }).unwrap();
        assert_eq!(db.tests_for_paths("a.rs", None).unwrap(), BTreeSet::from([("u".into(), "k".into())]), "{case}");
        let unread = db.unread_calls();
        if case == "member digest" {
            assert_eq!(unread.len(), 1, "{case}: {unread:?}");
            assert_eq!(unread[0].name, "the store's input sets", "{case}");
            assert_eq!(unread[0].reason, "its digest cannot be read", "{case}");
        } else {
            assert_eq!(unread.len(), 1, "{case}: {unread:?}");
            assert_eq!(unread[0].kind, UnreadKind::InputRecord, "{case}");
            assert_eq!(unread[0].name, "the store's input sets", "{case}");
            assert_eq!(unread[0].reason, "its position cannot be read", "{case}");
        }
    }
}

#[test]
fn tests_for_paths_names_links_with_unreadable_identity() {
    for column in ["scope", "owner", "key"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "holders", "holders", OpenMode::Write).unwrap();
        let digest = program_hash(b"[3]");
        raw(dir.path(), "holders").write(|store| {
            store.insert("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])).map_err(Db::kit)?;
            store.insert("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])).map_err(Db::kit)?;
            store.insert("input_members", values(&[("digest", &digest)], &[("position", 3)])).map_err(Db::kit)?;
            for owner in ["t", "u"] {
                store.insert("input_links", values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", &digest)], &[])).map_err(Db::kit)?;
            }
            for key in ["lost", "other"] {
                store.insert("registrations", values(&[("test", "t"), ("key", key), ("platform", "p")],
                    &[("duration_ms", 1), ("time", 1)])).map_err(Db::kit)?;
            }
            let mut link = values(&[("scope", "test"), ("owner", "t"), ("key", "lost"), ("digest", &digest)], &[]);
            link.insert(column.into(), TypedValue::Blob(vec![0xff]));
            store.insert("input_links", link).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        let holders = db.tests_for_paths("a.rs", None).unwrap();
        let mut expected = BTreeSet::from([("t".into(), "k".into()), ("u".into(), "k".into())]);
        if column == "key" {
            expected.insert(("t".into(), "lost".into()));
            expected.insert(("t".into(), "other".into()));
        }
        assert_eq!(holders, expected, "{column}");
        assert_eq!(db.tests_for_paths("a.rs", None).unwrap(), holders, "{column}");
        let unread = db.unread_calls();
        assert_eq!(unread.len(), 1, "{column}: {unread:?}");
        assert_eq!(unread[0].name, if column == "key" { "t" } else { "the store's input links" }, "{column}");
        assert_eq!(unread[0].reason, format!("its {column} cannot be read"), "{column}");
    }
}

#[test]
fn damaged_set_with_unreadable_test_link_key_keeps_owner_in_all_lookups() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "damaged-set", "damaged-set", OpenMode::Write).unwrap();
    let digest = program_hash(b"[3]");
    raw(dir.path(), "damaged-set").write(|store| {
        store.insert("input_sets", values(&[("digest", &digest), ("members", "not a member list")], &[])).map_err(Db::kit)?;
        let mut link = values(&[("scope", "test"), ("owner", "reader"), ("digest", &digest)], &[]);
        link.insert("key".into(), TypedValue::Blob(vec![0xff]));
        store.insert("input_links", link).map_err(Db::kit)?;
        for key in ["first", "second"] {
            store.insert("registrations", values(&[("test", "reader"), ("key", key), ("platform", "p")],
                &[("duration_ms", 1), ("time", 1)])).map_err(Db::kit)?;
        }
        Ok(())
    }).unwrap();
    let expected = BTreeSet::from([
        ("reader".into(), "first".into()), ("reader".into(), "second".into()),
    ]);
    for _ in 0..2 {
        assert_eq!(db.tests_for_paths("unrelated.rs", None).unwrap(), expected, "tests_for_paths");
        assert_eq!(db.readers("wt", "unrelated.rs").unwrap(), expected, "readers");
        assert_eq!(db.built_from("wt", "unrelated.rs", Some("unrelated-hash")).unwrap(), expected, "built_from");
    }
    let unread = db.unread_calls();
    let link_damage: Vec<_> = unread.iter().filter(|item| item.name == "reader" && item.reason == "its key cannot be read").collect();
    assert_eq!(link_damage.len(), 1, "{unread:?}");
    assert_eq!(link_damage[0].kind, UnreadKind::InputRecord);
}

#[test]
fn tests_for_paths_reports_both_damaged_link_columns_once() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "holders", "holders", OpenMode::Write).unwrap();
    let digest = program_hash(b"[3]");
    raw(dir.path(), "holders").write(|store| {
        store.insert("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])).map_err(Db::kit)?;
        store.insert("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])).map_err(Db::kit)?;
        store.insert("input_members", values(&[("digest", &digest)], &[("position", 3)])).map_err(Db::kit)?;
        store.insert("registrations", values(&[("test", "t"), ("key", "lost"), ("platform", "p")],
            &[("duration_ms", 1), ("time", 1)])).map_err(Db::kit)?;
        let mut link = values(&[("scope", "test"), ("owner", "t"), ("key", "lost"), ("digest", &digest)], &[]);
        link.insert("scope".into(), TypedValue::Blob(vec![0xff]));
        link.insert("key".into(), TypedValue::Blob(vec![0xff]));
        store.insert("input_links", link).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    assert!(db.tests_for_paths("a.rs", None).unwrap().is_empty());
    assert!(db.tests_for_paths("a.rs", None).unwrap().is_empty());
    let unread = db.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "the store's input links");
    assert!(unread[0].reason.contains("its scope cannot be read"), "{unread:?}");
    assert!(unread[0].reason.contains("its key cannot be read"), "{unread:?}");
}

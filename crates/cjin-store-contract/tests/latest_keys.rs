// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{History, Newest, Observations, Paths, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap};
use store_memory::Damage::{RowGone, SetGone};
use support::{both, damaged, run};

#[test]
fn latest_keys_returns_only_the_newest_keys_for_requested_tests() {
    both(|db| {
        let rows = [Row::new(WT, "module", "one")];
        db.save_run(&run("old", "pass", &[])).unwrap();
        db.save_runs(&[
            run("new", "pass", &[]),
            SavedRun { test: "b", ..run("with-rows", "pass", &rows) },
            SavedRun { test: "other", ..run("unasked", "pass", &rows) },
        ]).unwrap();
        let tests = ["a".into(), "b".into(), "absent".into()];
        let latest = db.latest_keys(&tests).unwrap();
        assert_eq!(latest, db.registrations_of(&tests).unwrap().latest_key);
        assert_eq!(latest, HashMap::from([
            ("a".into(), Newest::Usable("new".into())),
            ("b".into(), Newest::Usable("with-rows".into())),
        ]));
        assert!(db.latest_keys(&[]).unwrap().is_empty());
    });
}

#[test]
fn latest_keys_never_falls_back_from_an_unusable_newest_key() {
    let set = |key: &str| SetGone { test: "a".into(), key: key.into() };
    let row = |key: &str| RowGone { test: "a".into(), key: key.into() };
    for (case, damage, expected, keys) in [
        ("new set gone", vec![set("new")], Newest::Unusable, vec!["old"]),
        ("old set gone", vec![set("old")], Newest::Usable("new".into()), vec!["new"]),
        ("new row gone", vec![row("new")], Newest::Unusable, vec!["old"]),
        ("all sets gone", vec![set("old"), set("new")], Newest::Unusable, vec![]),
    ] {
        damaged(case, |db| {
            db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
            db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
        }, &damage, |db| {
            let tests = ["a".into()];
            let latest = HashMap::from([("a".into(), expected.clone())]);
            assert_eq!(db.latest_keys(&tests).unwrap(), latest, "{case}: latest_keys");
            let registrations = db.registrations_of(&tests).unwrap();
            assert_eq!(registrations.latest_key, latest, "{case}: registrations latest_key");
            assert_eq!(registrations.duration_ms.get("a"), Some(&42), "{case}: duration");
            let mut actual: Vec<_> = registrations.by_test.get("a").into_iter().flat_map(|v| v.keys().map(String::as_str)).collect();
            actual.sort_unstable();
            assert_eq!(actual, keys, "{case}: usable keys");
            assert_eq!(registrations.by_test.contains_key("a"), !keys.is_empty(), "{case}: by_test entry");
        });
    }
}

#[test]
fn tied_unusable_newest_key_in_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
    db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for statement in ["UPDATE registrations SET time = 1700000000000 WHERE test='a'", "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')"] {
        assert!(sql.execute(statement, []).unwrap() > 0, "{statement}");
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    let expected = HashMap::from([("a".into(), Newest::Unusable)]);
    assert_eq!(db.latest_keys(&["a".into()]).unwrap(), expected);
    let registrations = db.registrations_of(&["a".into()]).unwrap();
    assert_eq!(registrations.latest_key, expected);
    assert_eq!(registrations.by_test["a"].keys().map(String::as_str).collect::<Vec<_>>(), ["old"]);
    assert!(!registrations.duration_ms.contains_key("a"));
}

#[test]
fn a_skipped_newest_with_intact_inputs_is_usable_and_settled() {
    both(|db| {
        db.save_run(&run("old", "skipped", &[Row::new(WT, "one", "one")])).unwrap();
        db.save_run(&run("new", "skipped", &[Row::new(WT, "two", "two")])).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
        let tests = ["a".into()];
        let expected = HashMap::from([("a".into(), Newest::Usable("new".into()))]);
        assert_eq!(db.latest_keys(&tests).unwrap(), expected);
        assert_eq!(db.registrations_of(&tests).unwrap().latest_key, expected);
        assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::new());
    });
}

#[test]
fn unsettled_among_names_a_test_whose_newest_record_is_unusable_even_when_it_passed() {
    both(|db| {
        db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
        db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
        assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::new(), "usable newest");
    });

    let set = |key: &str| SetGone { test: "a".into(), key: key.into() };
    let row = |key: &str| RowGone { test: "a".into(), key: key.into() };
    for (case, outcome, damage, forget, prefix, expected) in [
        ("new set gone", "pass", vec![set("new")], false, "", BTreeSet::from(["a".to_string()])),
        ("skipped newest, set gone", "skipped", vec![set("new")], false, "", BTreeSet::from(["a".to_string()])),
        ("new row gone", "pass", vec![row("new")], false, "", BTreeSet::from(["a".to_string()])),
        ("old set gone", "pass", vec![set("old")], false, "", BTreeSet::new()),
        ("new set gone, all forgotten", "pass", vec![set("new")], true, "", BTreeSet::new()),
        ("new set gone, b prefix", "pass", vec![set("new")], false, "b", BTreeSet::new()),
    ] {
        damaged(case, |db| {
            db.save_run(&run("old", outcome, &[Row::new(WT, "one", "one")])).unwrap();
            db.save_run(&run("new", outcome, &[Row::new(WT, "two", "two")])).unwrap();
            db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
            if forget {
                assert_eq!(db.forget_test("a", &["old".into(), "new".into()], None).unwrap(), 2, "{case}");
            }
        }, &damage, |db| {
            assert_eq!(db.unsettled_among(&["b".into()]).unwrap(), BTreeSet::new(), "{case}: b");
            assert_eq!(db.unsettled_among(&[prefix.into()]).unwrap(), expected, "{case}");
        });
    }
}

#[test]
fn tied_unusable_newest_is_unsettled_in_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
    db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
    db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for statement in ["UPDATE registrations SET time = 1700000000000 WHERE test='a'", "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')"] {
        assert!(sql.execute(statement, []).unwrap() > 0, "{statement}");
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(db.unsettled_among(&["b".into()]).unwrap(), BTreeSet::new());
    assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::from(["a".to_string()]));
}

#[test]
fn latest_keys_answers_a_repeated_test_name_with_its_newest_key() {
    both(|db| {
        db.save_run(&run("old", "pass", &[])).unwrap();
        db.save_run(&run("new", "pass", &[])).unwrap();
        let tests = ["a".into(), "a".into()];
        let newest = HashMap::from([("a".into(), Newest::Usable("new".into()))]);
        assert_eq!(db.latest_keys(&tests).unwrap(), newest);
        assert_eq!(db.registrations_of(&tests).unwrap().latest_key, newest);
    });
}

#[test]
fn a_damaged_set_owner_is_picked_for_any_path() {
    let mut failed = Vec::new();
    for (case, statements) in [
        ("damaged members", vec![
            "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')",
            "DELETE FROM input_members WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')",
        ]),
        ("digest mismatch", vec![
            "UPDATE input_sets SET members=' ' || members WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')",
        ]),
        ("missing row", vec!["DELETE FROM input_rows WHERE name='member'"]),
    ] {
        for (label, mode, older) in [("ReadOnly", ReadOnly, ""), ("Write", Write, ""), (
            "ReadOnly at version 11 without calls", ReadOnly,
            "UPDATE _storagekit_migrations SET version=11 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE crate_builds DROP COLUMN time; DROP TABLE calls; DROP TABLE call_ids;",
        )] {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&SavedRun {
                group: Some(("g", "v", &[Row::new(WT, "member", "m")])),
                ..run("k", "pass", &[Row::new(GROUP, "g", "v")])
            }).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            for statement in &statements {
                assert!(sql.execute(statement, []).unwrap() > 0, "{case}: {statement}");
            }
            sql.execute_batch(older).unwrap();
            drop(sql);
            let db = open_store(dir.path(), "proof", "proof", mode).unwrap();
            for path in ["member", "elsewhere", "member", "elsewhere"] {
                let expected = BTreeSet::from([("a".to_string(), "k".to_string())]);
                let actual = db.tests_for_paths(path, None);
                if actual.as_ref() != Ok(&expected) {
                    failed.push(format!("{case}, {label}, {path}: {actual:?}"));
                }
            }
            if label.starts_with("ReadOnly at version") {
                let calls = db.unclosed_calls();
                if calls != Ok(Vec::new()) { failed.push(format!("{case}, {label}, unclosed_calls: {calls:?}")); }
                let mut check = |stage| {
                    let sql = Connection::open_with_flags(
                        store_path(dir.path(), "proof"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                    ).unwrap();
                    for table in ["calls", "call_ids"] {
                        let count: i64 = sql.query_row(
                            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1", [table], |row| row.get(0),
                        ).unwrap();
                        if count != 0 { failed.push(format!("{case}, {label}, {stage}: {table} exists")); }
                    }
                };
                check("open");
                drop(db);
                check("dropped");
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}


// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{History, Newest, Observations, Paths, RegistrationIndex, SavedRun, UNREADABLE_INPUTS, UNREADABLE_TIME};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet, HashMap};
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
fn a_key_with_registrations_but_no_standing_observation_is_never_newest() {
    for (case, older, expected) in [
        ("older key wins", true, HashMap::from([("a".into(), Newest::Usable("old".into()))])),
        ("only key", false, HashMap::new()),
    ] {
        both(|store| {
            if older {
                store.save_run(&run("old", "pass", &[])).unwrap();
            }
            store.save_run(&run("k", "error", &[])).unwrap();
            assert_eq!(store.forget_test("a", &["k".into()], None).unwrap(), 1, "{case}");
            let tests = ["a".into()];
            assert_eq!(store.latest_keys(&tests).unwrap(), expected, "{case}");
            assert_eq!(store.registrations_of(&tests).unwrap().latest_key, expected, "{case}");
        });
    }
}

#[test]
fn latest_keys_never_falls_back_from_an_unusable_newest_key() {
    let set = |key: &str| SetGone { test: "a".into(), key: key.into() };
    let row = |key: &str| RowGone { test: "a".into(), key: key.into() };
    let all: Vec<&str> = vec!["first", "new", "old"];
    let older: Vec<&str> = vec!["first", "old"];
    for (case, damage, expected, keys, missing) in [
        ("new set gone", vec![set("new")], Newest::Unusable("new".into()), vec![], all.clone()),
        ("old set gone", vec![set("old")], Newest::Usable("new".into()), vec!["new"], older.clone()),
        ("new row gone", vec![row("new")], Newest::Unusable("new".into()), vec![], all.clone()),
        ("old row gone", vec![row("old")], Newest::Usable("new".into()), vec!["new"], older.clone()),
        ("first set gone", vec![set("first")], Newest::Usable("new".into()), vec!["new", "old"], vec!["first"]),
        ("all sets gone", vec![set("old"), set("new")], Newest::Unusable("new".into()), vec![], all.clone()),
    ] {
        let missing: Vec<(&str, &str)> = missing.into_iter().map(|key| (key, UNREADABLE_INPUTS)).collect();
        damaged(case, ReadOnly, |db| {
            db.save_run(&run("first", "pass", &[Row::new(WT, "zero", "zero")])).unwrap();
            db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
            db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
        }, &damage, |db| {
            let tests = ["a".into()];
            let latest = HashMap::from([("a".into(), expected.clone())]);
            assert_eq!(db.latest_keys(&tests).unwrap(), latest, "{case}: latest_keys");
            let registrations = db.registrations_of(&tests).unwrap();
            assert_eq!(registrations.latest_key, latest, "{case}: registrations latest_key");
            assert_eq!(registrations.duration_ms.get("a"), Some(&42), "{case}: duration");
            let mut actual: Vec<&str> = registrations.by_test.get("a").into_iter().flat_map(|v| v.keys().map(String::as_str)).collect();
            actual.sort_unstable();
            assert_eq!(actual, keys, "{case}: usable keys");
            assert_eq!(registrations.by_test.contains_key("a"), !keys.is_empty(), "{case}: by_test entry");
            assert_eq!(missing_of(&registrations), missing, "{case}: missing keys");
        });
    }
}

fn missing_of(registrations: &cjin_store::Registrations) -> Vec<(&str, &str)> {
    registrations.missing.get("a").into_iter().flatten().map(|(key, reason)| (key.as_str(), reason.as_str())).collect()
}

fn check_keyless(db: &dyn cjin_store::Store, sql: &Connection, case: &str, newest: Newest) {
    assert_eq!(sql.execute("UPDATE observations SET key=X'ff' WHERE test='a' AND key='other'", []).unwrap(), 1, "{case}");
    assert_eq!(sql.execute("DELETE FROM registrations WHERE test='a' AND key='other'", []).unwrap(), 1, "{case}");
    let tests = ["a".into()];
    let expected = HashMap::from([("a".into(), newest)]);
    assert_eq!(db.latest_keys(&tests).unwrap(), expected, "{case}: latest_keys");
    assert_eq!(db.registrations_of(&tests).unwrap().latest_key, expected, "{case}: registrations");
}

#[test]
fn a_key_is_timed_by_its_newest_observation_not_its_registration_against_a_keyless_record_in_database() {
    for (case, keyless, newest) in [
        ("between observation and registration", 20, Newest::Unusable("K".into())),
        ("before observation", 5, Newest::Usable("K".into())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        db.save_runs(&[run("K", "pass", &[]), run("other", "pass", &[])]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE registrations SET time=30 WHERE test='a' AND key='K'", []).unwrap(), 1, "{case}");
        assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE test='a' AND key='K'", []).unwrap(), 1, "{case}");
        assert_eq!(sql.execute("UPDATE observations SET time=?1 WHERE test='a' AND key='other'", [keyless]).unwrap(), 1, "{case}");
        check_keyless(&db, &sql, case, newest);
    }
}

#[test]
fn a_key_made_missing_by_a_keyless_record_answers_unusable_in_database() {
    for (case, keyed, keyless, newest) in [
        ("newer keyless", 10, 20, Newest::Unusable("k".into())),
        ("older keyless", 20, 10, Newest::Usable("k".into())),
        ("equal time", 20, 20, Newest::Unusable("k".into())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for (key, time) in [("k", keyed), ("other", keyless)] {
            let id = db.save_run(&run(key, "pass", &[])).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=?1 WHERE id=?2", (time, &id)).unwrap(), 1, "{case}");
        }
        check_keyless(&db, &sql, case, newest);
    }
}

#[test]
fn a_key_whose_newest_record_was_forgotten_is_timed_by_its_standing_record_against_a_keyless_record_in_database() {
    for (case, passes, forgotten, newest) in [
        ("only key", vec![("K", 10), ("other", 20)], "K", Newest::Unusable("K".into())),
        ("older key wins", vec![("A", 10), ("B", 20), ("other", 25)], "A", Newest::Unusable("B".into())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let save = |key: &str, outcome: &str, time: i64| {
            let id = db.save_run(&run(key, outcome, &[])).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=?1 WHERE id=?2", (time, &id)).unwrap(), 1, "{case}");
            id
        };
        for (key, time) in passes {
            save(key, "pass", time);
        }
        let id = save(forgotten, "error", 30);
        assert_eq!(sql.execute("UPDATE observations SET forgotten=1 WHERE id=?1", [id]).unwrap(), 1, "{case}");
        check_keyless(&db, &sql, case, newest);
    }
}

#[test]
fn a_key_whose_only_newer_record_was_forgotten_is_not_picked_on_its_strength() {
    both(|db| {
        db.save_run(&run("first", "error", &[])).unwrap();
        db.save_run(&run("second", "pass", &[])).unwrap();
        db.save_run(&run("first", "pass", &[])).unwrap();
        assert_eq!(db.forget_passes(&[("a".into(), vec!["first".into()])]), Ok(1));
        let tests = ["a".into()];
        let expected = HashMap::from([("a".into(), Newest::Usable("second".into()))]);
        assert_eq!(db.latest_keys(&tests).unwrap(), expected);
        assert_eq!(db.registrations_of(&tests).unwrap().latest_key, expected);
    });
}

#[test]
fn a_key_whose_records_were_all_forgotten_is_not_made_missing_by_another_keys_unreadable_inputs() {
    let j_inputs = [Row::new(WT, "one", "one")];
    let k_inputs = [Row::new(WT, "two", "two")];
    let j = run("j", "pass", &j_inputs);
    let k = run("k", "pass", &k_inputs);
    for (case, order, gone, missing) in [
        ("cleared key newer", [&j, &k], vec!["j"], vec!["j"]),
        ("cleared key older", [&k, &j], vec!["j"], vec!["j"]),
        ("cleared key with its own inputs gone", [&k, &j], vec!["j", "k"], vec!["j", "k"]),
    ] {
        let damage: Vec<_> = gone.iter().map(|key| SetGone { test: "a".into(), key: (*key).into() }).collect();
        damaged(case, Write, |db| {
            for saved in order {
                db.save_run(saved).unwrap();
            }
            assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 1, "{case}");
        }, &damage, |db| {
            let tests = ["a".into()];
            let expected: BTreeMap<String, String> = missing.iter().map(|key| ((*key).into(), UNREADABLE_INPUTS.into())).collect();
            assert_eq!(db.registrations_of(&tests).unwrap().missing["a"], expected, "{case}");
            assert_eq!(db.latest_keys(&tests).unwrap(),
                HashMap::from([("a".into(), Newest::Unusable("j".into()))]), "{case}");
        });
    }
}

#[test]
fn tied_unusable_newest_key_in_database() {
    for (case, saved, gone, newest, missing) in [
        ("unusable sorts first", ["old", "new"], vec!["new"], "new", vec!["new", "old"]),
        ("two unusable", ["b", "a"], vec!["a", "b"], "a", vec!["a", "b"]),
        ("unusable sorts last", ["a", "b"], vec!["b"], "b", vec!["a", "b"]),
    ] {
        let missing: Vec<(&str, &str)> = missing.into_iter().map(|key| (key, UNREADABLE_INPUTS)).collect();
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        for key in saved {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
        }
        drop(db);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert!(sql.execute("UPDATE observations SET time = 1700000000000 WHERE test='a'", []).unwrap() > 0, "{case}: tie");
        for key in &gone {
            let statement = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key=?1)";
            assert!(sql.execute(statement, [key]).unwrap() > 0, "{case}: {key} gone");
        }
        drop(sql);
        let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
        let expected = HashMap::from([("a".into(), Newest::Unusable(newest.into()))]);
        assert_eq!(db.latest_keys(&["a".into()]).unwrap(), expected, "{case}: latest_keys");
        let registrations = db.registrations_of(&["a".into()]).unwrap();
        assert_eq!(registrations.latest_key, expected, "{case}: registrations latest_key");
        assert!(!registrations.by_test.contains_key("a"), "{case}: usable keys: {:?}", registrations.by_test);
        assert_eq!(missing_of(&registrations), missing, "{case}: missing keys");
        assert!(!registrations.duration_ms.contains_key("a"), "{case}: duration");
    }
}

#[test]
fn a_record_whose_time_cannot_be_read_is_unusable_and_counts_as_newest_in_database() {
    for (case, gone, first) in [
        ("inputs gone", "old", UNREADABLE_TIME),
        ("inputs readable", "", UNREADABLE_TIME),
        ("an older key's inputs gone", "first", UNREADABLE_INPUTS),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        for key in ["first", "old", "new"] {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
        }
        drop(db);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert!(sql.execute("UPDATE observations SET time = 'never' WHERE test='a' AND key='old'", []).unwrap() > 0, "{case}");
        if !gone.is_empty() {
            let statement = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key=?1)";
            assert!(sql.execute(statement, [gone]).unwrap() > 0, "{case}");
        }
        drop(sql);
        let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
        let expected = HashMap::from([("a".into(), Newest::Unusable("old".into()))]);
        assert_eq!(db.latest_keys(&["a".into()]).unwrap(), expected, "{case}: latest_keys");
        let registrations = db.registrations_of(&["a".into()]).unwrap();
        assert_eq!(registrations.latest_key, expected, "{case}: registrations latest_key");
        assert!(!registrations.by_test.contains_key("a"), "{case}: usable keys: {:?}", registrations.by_test);
        let expected = [("first", first), ("new", UNREADABLE_TIME), ("old", UNREADABLE_TIME)];
        assert_eq!(missing_of(&registrations), expected, "{case}: missing keys");
    }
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
        damaged(case, ReadOnly, |db| {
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
    for statement in ["UPDATE observations SET time = 1700000000000 WHERE test='a'", "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')"] {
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
            "UPDATE _storagekit_migrations SET version=11 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE crate_builds DROP COLUMN time; ALTER TABLE observations DROP COLUMN build; DROP TABLE calls; DROP TABLE call_ids;",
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


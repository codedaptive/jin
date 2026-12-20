// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Newest, Observations, Paths, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap};
use support::{both, run};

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
    let delete_new = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')";
    for (case, statements, expected) in [
        ("new set gone", vec![delete_new], Some(Newest::Unusable)),
        ("old set gone", vec!["DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old')"], Some(Newest::Usable("new".into()))),
        ("new row gone", vec!["DELETE FROM input_rows WHERE name='two'"], Some(Newest::Unusable)),
        ("all sets gone", vec!["DELETE FROM input_sets"], Some(Newest::Unusable)),
        ("tied newest, one set gone", vec!["UPDATE registrations SET time = 1700000000000 WHERE test='a'", delete_new], Some(Newest::Unusable)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
        db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
        db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
        drop(db);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for statement in statements {
            assert!(sql.execute(statement, []).unwrap() > 0, "{case}: {statement}");
        }
        drop(sql);
        let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
        let tests = ["a".into()];
        let expected: HashMap<_, _> = expected.into_iter().map(|value| ("a".into(), value)).collect();
        assert_eq!(db.latest_keys(&tests).unwrap(), expected, "{case}");
        let registrations = db.registrations_of(&tests).unwrap();
        assert_eq!(registrations.latest_key, expected, "{case}");
        if case == "tied newest, one set gone" {
            assert_eq!(registrations.by_test["a"].keys().map(String::as_str).collect::<Vec<_>>(), ["old"]);
            assert!(!registrations.duration_ms.contains_key("a"));
        }
    }
}

fn older_store(dir: &std::path::Path, version: i64, case: &str, statements: &[&str]) {
    let db = open_store(dir, "proof", Write).unwrap();
    db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
    db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
    drop(db);
    to_older(dir, version, case, statements);
}

fn to_older(dir: &std::path::Path, version: i64, case: &str, statements: &[&str]) {
    let sql = Connection::open(store_path(dir, "proof")).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM input_blocks", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0, "version {version}, {case}");
    sql.execute_batch(&format!("\
        INSERT INTO input_blocks(id, data) SELECT 0, json_group_array(json_array(kind, name, hash)) \
        FROM (SELECT kind, name, hash FROM input_rows ORDER BY position); \
        DROP TABLE input_members; DROP TABLE input_rows; \
        UPDATE _storagekit_migrations SET version={version} WHERE kit_id='ccjin';"
    )).unwrap();
    for statement in statements {
        assert!(sql.execute(statement, []).unwrap() > 0, "version {version}, {case}: {statement}");
    }
    let actual_version: i64 = sql.query_row(
        "SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)
    ).unwrap();
    assert_eq!(actual_version, version, "version {version}, {case}");
}

#[test]
fn an_older_store_with_a_damaged_group_set_picks_the_group_owner_for_any_path() {
    let mut failed = Vec::new();
    for version in [2, 3, 4] {
        for (case, statement) in [
            ("damaged group members", "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')"),
            ("digest mismatch", "UPDATE input_sets SET members=' ' || members WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')"),
            ("gap", "UPDATE input_blocks SET id = 1"),
            ("damaged block", "UPDATE input_blocks SET data = 'not json'"),
            ("no blocks", "DELETE FROM input_blocks"),
        ] {
            for (label, mode) in [("ReadOnly", ReadOnly), ("Write", Write)] {
                let dir = tempfile::tempdir().unwrap();
                let db = open_store(dir.path(), "proof", Write).unwrap();
                db.save_run(&SavedRun {
                    group: Some(("g", "v", &[Row::new(WT, "member", "m")])),
                    ..run("k", "pass", &[Row::new(GROUP, "g", "v")])
                }).unwrap();
                drop(db);
                to_older(dir.path(), version, case, &[statement]);
                let db = open_store(dir.path(), "proof", mode).unwrap();
                for path in ["member", "elsewhere"] {
                    let expected = BTreeSet::from([("a".to_string(), "k".to_string())]);
                    let actual = db.tests_for_paths(path, None);
                    if actual.as_ref() != Ok(&expected) {
                        failed.push(format!("version {version}, {case}, {label}, {path}: {actual:?}"));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn an_upgraded_store_without_the_marker_picks_the_damaged_set_owner_for_any_path() {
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
            "ReadOnly at version 7", ReadOnly,
            "UPDATE _storagekit_migrations SET version=7 WHERE kit_id='ccjin'; DROP TABLE calls; DROP TABLE call_ids;",
        )] {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", Write).unwrap();
            db.save_run(&SavedRun {
                group: Some(("g", "v", &[Row::new(WT, "member", "m")])),
                ..run("k", "pass", &[Row::new(GROUP, "g", "v")])
            }).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            sql.execute("DELETE FROM call_ids WHERE slot = 1", []).unwrap();
            for statement in &statements {
                assert!(sql.execute(statement, []).unwrap() > 0, "{case}: {statement}");
            }
            sql.execute_batch(older).unwrap();
            drop(sql);
            let db = open_store(dir.path(), "proof", mode).unwrap();
            for path in ["member", "elsewhere"] {
                let expected = BTreeSet::from([("a".to_string(), "k".to_string())]);
                let actual = db.tests_for_paths(path, None);
                if actual.as_ref() != Ok(&expected) {
                    failed.push(format!("{case}, {label}, {path}: {actual:?}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn the_repair_runs_only_on_the_first_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    db.save_run(&SavedRun {
        group: Some(("g", "v", &[Row::new(WT, "member", "m")])),
        ..run("k", "pass", &[Row::new(GROUP, "g", "v")])
    }).unwrap();
    db.save_run(&SavedRun {
        test: "b", ..run("k2", "pass", &[Row::new(WT, "two", "two")])
    }).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("DELETE FROM call_ids WHERE slot = 1", []).unwrap();
    for statement in [
        "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')",
        "DELETE FROM input_members WHERE digest=(SELECT digest FROM input_links WHERE scope='group' AND owner='g' AND key='v')",
    ] {
        assert!(sql.execute(statement, []).unwrap() > 0, "{statement}");
    }
    drop(sql);
    drop(open_store(dir.path(), "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for statement in [
        "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner='b' AND key='k2')",
        "DELETE FROM input_members WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner='b' AND key='k2')",
    ] {
        assert!(sql.execute(statement, []).unwrap() > 0, "{statement}");
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(db.tests_for_paths("elsewhere", None).unwrap(), BTreeSet::from([("a".to_string(), "k".to_string())]));
}

#[test]
fn an_older_store_read_only_finds_the_readers_of_a_row() {
    let mut failed = Vec::new();
    for version in [2, 3, 4] {
        let dir = tempfile::tempdir().unwrap();
        older_store(dir.path(), version, "nothing gone", &[]);
        let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
        for (name, hash, key) in [("two", None, "new"), ("one", Some("one"), "old")] {
            let expected = BTreeSet::from([("a".to_string(), key.to_string())]);
            let actual = db.tests_for_paths(name, hash);
            if actual.as_ref() != Ok(&expected) {
                failed.push(format!("version {version}, {name}, {hash:?}: {actual:?}, expected {expected:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn a_writing_open_of_an_older_store_with_damaged_inputs_keeps_the_store_usable() {
    let mut failed = Vec::new();
    for version in [2, 3, 4] {
        for (case, statements, newest) in [
            ("gap", vec!["UPDATE input_blocks SET id = 1"], Newest::Unusable),
            ("damaged block", vec!["UPDATE input_blocks SET data = 'not json'"], Newest::Unusable),
            ("damaged members", vec!["UPDATE input_sets SET members = 'not json' WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')"], Newest::Unusable),
            ("nothing gone", vec![], Newest::Usable("new".into())),
        ] {
            let dir = tempfile::tempdir().unwrap();
            older_store(dir.path(), version, case, &statements);
            let db = match open_store(dir.path(), "proof", Write) {
                Ok(db) => db,
                Err(error) => {
                    failed.push(format!("version {version}, {case}: writing open: {error:?}"));
                    continue;
                }
            };
            let tests = ["a".into()];
            let expected = HashMap::from([("a".into(), newest)]);
            let before = db.latest_keys(&tests);
            if before.as_ref() != Ok(&expected) {
                failed.push(format!("version {version}, {case}: before save: {before:?}, expected {expected:?}"));
            }
            if let Err(error) = db.save_run(&SavedRun {
                test: "b", ..run("third", "pass", &[Row::new(WT, "three", "three"), Row::new(WT, "four", "four")])
            }) {
                failed.push(format!("version {version}, {case}: save b: {error}"));
            }
            let after = db.latest_keys(&tests);
            if after.as_ref() != Ok(&expected) {
                failed.push(format!("version {version}, {case}: after save: {after:?}, expected {expected:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn an_older_store_read_only_answers_unusable_when_the_newest_set_is_gone() {
    let mut failed = Vec::new();
    for version in [2, 3, 4] {
        for (case, statements, newest) in [
            ("new set gone", vec!["DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')"], Newest::Unusable),
            ("new row gone", vec!["UPDATE input_blocks SET data = json_remove(data, '$[1]')"], Newest::Unusable),
            ("damaged block", vec!["UPDATE input_blocks SET data = 'not json'"], Newest::Unusable),
            ("old set gone", vec!["DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old')"], Newest::Usable("new".into())),
            ("nothing gone", vec![], Newest::Usable("new".into())),
        ] {
            let dir = tempfile::tempdir().unwrap();
            older_store(dir.path(), version, case, &statements);

            let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
            let tests = ["a".into()];
            let expected = HashMap::from([("a".into(), newest.clone())]);
            let mut errors = Vec::new();
            let latest = db.latest_keys(&tests);
            if latest.as_ref() != Ok(&expected) {
                errors.push(format!("latest_keys: {latest:?}, expected {expected:?}"));
            }
            match db.registrations_of(&tests) {
                Ok(registrations) => {
                    if registrations.latest_key != expected {
                        errors.push(format!("registrations latest_key: {:?}, expected {expected:?}", registrations.latest_key));
                    }
                    if case == "nothing gone" {
                        let rows = registrations.by_test.get("a").and_then(|keys| keys.get("new")).map(|rows| rows.to_vec());
                        let expected_rows = Some(vec![Row::new(WT, "two", "two")]);
                        if rows != expected_rows {
                            errors.push(format!("registration rows: {rows:?}, expected {expected_rows:?}"));
                        }
                    }
                }
                Err(error) => errors.push(format!("registrations_of: {error}")),
            }
            let expected_unsettled = if newest == Newest::Unusable {
                BTreeSet::from(["a".to_string()])
            } else {
                BTreeSet::new()
            };
            let unsettled = db.unsettled_among(&["".into()]);
            if unsettled.as_ref() != Ok(&expected_unsettled) {
                errors.push(format!("unsettled_among: {unsettled:?}, expected {expected_unsettled:?}"));
            }
            if !errors.is_empty() {
                failed.push(format!("version {version}, {case}: {}", errors.join("; ")));
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn unsettled_among_names_a_test_whose_newest_record_is_unusable_even_when_it_passed() {
    both(|db| {
        db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
        db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
        assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::new(), "usable newest");
    });

    let delete_new = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')";
    let mut failed = Vec::new();
    for (case, statements, forget, prefix, expected) in [
        ("new set gone", vec![delete_new], false, "", BTreeSet::from(["a".to_string()])),
        ("new row gone", vec!["DELETE FROM input_rows WHERE name='two'"], false, "", BTreeSet::from(["a".to_string()])),
        ("tied newest, one set gone", vec!["UPDATE registrations SET time = 1700000000000 WHERE test='a'", delete_new], false, "", BTreeSet::from(["a".to_string()])),
        ("old set gone", vec!["DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old')"], false, "", BTreeSet::new()),
        ("new set gone, all forgotten", vec![delete_new], true, "", BTreeSet::new()),
        ("new set gone, b prefix", vec![delete_new], false, "b", BTreeSet::new()),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", Write).unwrap();
            db.save_run(&run("old", "pass", &[Row::new(WT, "one", "one")])).unwrap();
            db.save_run(&run("new", "pass", &[Row::new(WT, "two", "two")])).unwrap();
            db.save_run(&SavedRun { test: "b", ..run("plain", "pass", &[]) }).unwrap();
            if forget {
                assert_eq!(db.forget_test("a", &["old".into(), "new".into()]).unwrap(), 2, "{case}");
            }
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            for statement in statements {
                assert!(sql.execute(statement, []).unwrap() > 0, "{case}: {statement}");
            }
            drop(sql);
            let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
            assert_eq!(db.unsettled_among(&["b".into()]).unwrap(), BTreeSet::new(), "{case}: b");
            assert_eq!(db.unsettled_among(&[prefix.into()]).unwrap(), expected, "{case}");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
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

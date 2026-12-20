// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{Newest, Observations, RegistrationIndex, SavedRun};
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
    for (case, outcome, statements, forget, prefix, expected) in [
        ("new set gone", "pass", vec![delete_new], false, "", BTreeSet::from(["a".to_string()])),
        ("skipped newest, set gone", "skipped", vec![delete_new], false, "", BTreeSet::from(["a".to_string()])),
        ("new row gone", "pass", vec!["DELETE FROM input_rows WHERE name='two'"], false, "", BTreeSet::from(["a".to_string()])),
        ("tied newest, one set gone", "pass", vec!["UPDATE registrations SET time = 1700000000000 WHERE test='a'", delete_new], false, "", BTreeSet::from(["a".to_string()])),
        ("old set gone", "pass", vec!["DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old')"], false, "", BTreeSet::new()),
        ("new set gone, all forgotten", "pass", vec![delete_new], true, "", BTreeSet::new()),
        ("new set gone, b prefix", "pass", vec![delete_new], false, "b", BTreeSet::new()),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", Write).unwrap();
            db.save_run(&run("old", outcome, &[Row::new(WT, "one", "one")])).unwrap();
            db.save_run(&run("new", outcome, &[Row::new(WT, "two", "two")])).unwrap();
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

// codechi:test zut
use super::super::predicates::{keys, values};
use crate::open_store;
use ccsrv_db::OpenMode;
use cjin_store::{Observations, RegistrationIndex, SavedRun};

#[test]
fn a_tie_between_registrations_from_before_the_upgrade_answers_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "tie", OpenMode::Write).unwrap();
    let test = "p:old";
    for key in ["first", "second"] {
        let run = SavedRun { test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "t", group: None };
        db.save_run(&run).unwrap();
    }
    db.0.write(|store| {
        for key in ["first", "second"] {
            let row = values(&[("test", test), ("key", key), ("platform", "p")], &[("duration_ms", 1), ("time", 1_700_000_000_000)]);
            store.upsert("registrations", row, &keys(&["test", "key"])).map_err(ccsrv_db::Db::kit)?;
        }
        Ok(())
    }).unwrap();
    assert_eq!(db.latest_keys(&[test.to_string()]).unwrap().get(test), None);
    let found = db.registrations_of(&[test.to_string()]).unwrap();
    assert_eq!(found.latest_key.get(test), None, "a tie was read as a newest registration");
    assert!(!found.by_test.contains_key(test), "a tied registration can still answer: {:?}", found.by_test);
    let run = SavedRun { test, key: "third", rows: &[], duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "t", group: None };
    db.save_run(&run).unwrap();
    assert_eq!(db.registrations_of(&[test.to_string()]).unwrap().latest_key[test], "third");
    assert_eq!(db.latest_keys(&[test.to_string()]).unwrap().get(test).map(String::as_str), Some("third"));
}

#[test]
fn links_to_one_input_set_share_its_rows_within_a_call() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "shared", OpenMode::Write).unwrap();
    let rows = [cjin_rows::Row::new("wt", "src/lib.rs", "h1"), cjin_rows::Row::new("wt", "src/main.rs", "h2")];
    let run = |test, key| SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "t", group: None };
    db.save_runs(&[run("p:a", "k1"), run("p:a", "k2"), run("p:b", "k1")]).unwrap();
    let found = db.registrations_of(&["p:a".into(), "p:b".into()]).unwrap();
    let a1 = &found.by_test["p:a"]["k1"];
    for (case, other) in [("same test, other key", &found.by_test["p:a"]["k2"]), ("other test", &found.by_test["p:b"]["k1"])] {
        assert_eq!(**other, rows, "{case}: rows");
        assert!(std::ptr::eq(a1.as_ptr(), other.as_ptr()), "{case}: the set's rows were built twice");
    }
}

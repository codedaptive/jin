// codechi:test zut
use super::super::predicates::{keys, values};
use crate::open_store;
use ccsrv_db::OpenMode;
use cjin_store::{Newest, Observations, RegistrationIndex, SavedRun};

#[test]
fn a_tie_between_registrations_from_before_the_upgrade_answers_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "tie", "tie", OpenMode::Write).unwrap();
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
    assert_eq!(found.duration_ms.get(test), None);
    assert_eq!(found.latest_key.get(test), None, "a tie was read as a newest registration");
    assert!(!found.by_test.contains_key(test), "a tied registration can still answer: {:?}", found.by_test);
    let run = SavedRun { test, key: "third", rows: &[], duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "t", group: None };
    db.save_run(&run).unwrap();
    assert_eq!(db.registrations_of(&[test.to_string()]).unwrap().latest_key[test], Newest::Usable("third".into()));
    assert_eq!(db.latest_keys(&[test.to_string()]).unwrap()[test], Newest::Usable("third".into()));
}

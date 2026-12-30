// codechi:test zit
use crate::opening::open_store::open_store;
use crate::support::predicates::{eq, values, Values};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Text};
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Observations, SavedRun, StoredOutcome};

#[test]
fn observation_of_names_unreadable_cells() {
    let mut failures = Vec::new();
    for (label, field, cell, expected) in [
        ("readable test", "test", Text("p:t".into()), StoredOutcome::Result("pass".into())),
        ("text serial", "serial", Text("x".into()), StoredOutcome::Damaged("its output cannot be read".into())),
        ("blob test", "test", Blob(vec![1]), StoredOutcome::Damaged("its test cannot be read".into())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "lookup", "lookup", OpenMode::Write).unwrap();
        let id = db.save_run(&SavedRun {
            test: "p:t", key: "k", outcome: "pass", rows: &[], duration_ms: Some(1), platform: "p", output: "log", caller: "t", group: None, reason: None,
        }, &[]).unwrap();
        db.0.write(|store| {
            store.insert("outputs", values(&[("id", "other"), ("text", "other log")], &[("serial", 0)])).map_err(Db::kit)?;
            store.update("observations", Values::from([(field.into(), cell)]), &eq("observations", "id", &id)).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        let actual = db.observation_of(&id).unwrap().unwrap().outcome;
        match (&actual, &expected) {
            (StoredOutcome::Damaged(reason), StoredOutcome::Damaged(why)) if reason.contains(why) => (),
            _ if actual == expected => (),
            _ => failures.push(format!("{label}: got {actual:?}, expected {expected:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// codechi:test zit
use crate::opening::open_store::open_store;
use crate::support::predicates::{eq, Values};
use ccsrv_db::persistence_kit::TypedValue;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Observations, SavedRun};

#[test]
fn replacing_a_key_does_not_keep_a_blob_id_as_empty_text() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "replace", "replace", OpenMode::Write).unwrap();
    for cell in [TypedValue::Text(String::new()), TypedValue::Blob(vec![1])] {
        let id = db.save_run(&SavedRun {
            test: "t", key: "k", outcome: "pass", rows: &[], duration_ms: Some(1), platform: "p", output: "log", caller: "t", group: None, reason: None,
        }, &[]).unwrap();
        db.0.write(|store| {
            store.update("observations", Values::from([("id".into(), cell)]), &eq("observations", "id", &id)).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
    }
    let kept = db.observation_of("").unwrap().unwrap().id;
    db.save_runs_replacing(&[], "", "", &[], &[("t".into(), vec!["k".into()])], &[kept], &[]).unwrap();
    assert!(db.observation_of("").unwrap().is_some(), "empty text id must be kept");
    assert_eq!(db.clear_tests(&["t".into()]).unwrap(), 1, "blob id must already be forgotten");
}

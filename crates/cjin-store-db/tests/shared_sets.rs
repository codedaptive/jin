// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::{Observations, RegistrationIndex, SavedRun};
use cjin_store_db::open_store;

#[test]
fn links_to_one_input_set_share_its_rows_within_a_call() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "shared", "shared", OpenMode::Write).unwrap();
    let rows = [cjin_rows::Row::new("wt", "src/lib.rs", "h1"), cjin_rows::Row::new("wt", "src/main.rs", "h2")];
    let run = |test, key| SavedRun { test, key, rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass", output: "", caller: "t", group: None, reason: None };
    db.save_runs(&[run("p:a", "k1"), run("p:a", "k2"), run("p:b", "k1")], &[]).unwrap();
    let found = db.registrations_of(&["p:a".into(), "p:b".into()]).unwrap();
    let a1 = &found.by_test["p:a"]["k1"];
    for (case, other) in [("same test, other key", &found.by_test["p:a"]["k2"]), ("other test", &found.by_test["p:b"]["k1"])] {
        assert_eq!(**other, rows, "{case}: rows");
        assert!(std::ptr::eq(a1.as_ptr(), other.as_ptr()), "{case}: the set's rows were built twice");
    }
}

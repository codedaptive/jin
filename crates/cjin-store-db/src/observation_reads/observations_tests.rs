// codechi:test zit
use crate::opening::open_store::open_store;
use crate::support::predicates::{eq, values};
use crate::Database;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Observations, SavedRun};

const SKIP: &str = "the runner did not run exactly one test: 1 skipped";

fn errors_with_zero_output(db: &Database) -> (String, String) {
    let save = |test| db.save_run(&SavedRun {
        test, key: "k", outcome: "error", rows: &[], duration_ms: Some(1), platform: "p", output: "log", caller: "t", group: None, reason: None,
    }, &[]).unwrap();
    let readable = save("p:readable");
    let damaged = save("p:damaged");
    db.0.write(|store| {
        store.insert("outputs", values(&[("id", "other"), ("text", &format!("other log\n{SKIP}"))], &[("serial", 0)])).map_err(Db::kit)?;
        store.update("outputs", values(&[("text", SKIP)], &[]), &eq("outputs", "id", &readable)).map_err(Db::kit)?;
        store.update("observations", values(&[("serial", "x")], &[]), &eq("observations", "id", &damaged)).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    (readable, damaged)
}

#[test]
fn output_for_requires_a_readable_serial() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "output", "output", OpenMode::Write).unwrap();
    let (readable, damaged) = errors_with_zero_output(&db);
    for (label, id, expected) in [("integer serial", readable, Ok(SKIP)), ("text serial", damaged, Err("its output cannot be read"))] {
        let result = db.output_for(&id);
        match expected {
            Ok(text) => assert_eq!(result, Ok(Some(text.into())), "{label}"),
            Err(why) => assert!(matches!(&result, Err(e) if e.contains(why)), "{label}: {result:?}"),
        }
    }
}

#[test]
fn unsettled_among_does_not_borrow_a_skip_from_serial_zero() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "errors", "errors", OpenMode::Write).unwrap();
    errors_with_zero_output(&db);
    let found = db.unsettled_among(&["p:".into()]).unwrap();
    for (test, expected) in [("p:readable", false), ("p:damaged", true)] {
        assert_eq!(found.contains(test), expected, "{test}: {found:?}");
    }
}

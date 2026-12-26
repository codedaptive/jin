// codechi:test zit
use super::output_of;
use crate::predicates::{eq, values};
use crate::open_store;
use ccsrv_db::{Db, OpenMode};
use cjin_store::{Observations, SavedRun};

#[test]
fn missing_output_distinguishes_cleared_live_and_unknown_observations() {
    for (case, forgotten, known, expected) in [
        ("cleared", true, true, Ok(None)),
        ("live", false, true, Err("its output cannot be read".to_string())),
        ("unknown", false, false, Ok(None)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let id = db.save_run(&SavedRun {
            test: "test", key: "key", rows: &[], duration_ms: 0, platform: "local",
            outcome: "pass", output: "output", caller: "", group: None,
        }).unwrap();
        db.write("damage", |store| {
            assert_eq!(store.delete("outputs", &eq("outputs", "id", &id)).map_err(Db::kit)?, 1);
            if forgotten {
                assert_eq!(store.update("observations", values(&[], &[("forgotten", 1)]), &eq("observations", "id", &id)).map_err(Db::kit)?, 1);
            }
            Ok(())
        }).unwrap();
        let query_id = if known { id.as_str() } else { "unknown" };
        assert_eq!(db.read("output_of", |store| output_of(store, query_id)).unwrap(), expected, "{case}");
    }
}

// codechi:test zit
use crate::{inputs::among_ints, open_store, predicates::values};
use ccsrv_db::{Db, OpenMode};
use cjin_store::Observations;

#[test]
fn read_only_without_a_marker_requires_no_error_rows() {
    for outcome in ["pass", "error"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "x", OpenMode::Write).unwrap();
        db.0.write(|store| {
            store.delete("call_ids", &among_ints("call_ids", "slot", &[2])).map_err(Db::kit)?;
            store.insert("observations", values(
                &[("id", "id"), ("test", "test"), ("key", "key"), ("outcome", outcome), ("caller", "test")],
                &[("forgotten", 0), ("time", 0), ("versions", 0)],
            )).map_err(Db::kit)?;
            Ok(())
        }).unwrap();
        drop(db);
        let reader = open_store(dir.path(), "x", OpenMode::ReadOnly).unwrap();
        let result = reader.observations_of(&["test".into()]);
        if outcome == "pass" {
            assert_eq!(result.unwrap()[&("test".into(), "key".into())][0].outcome, "pass");
        } else {
            assert_eq!(result.unwrap_err(),
                "store unusable for this call: the store is settling older results; the next writing call continues it, or ccjin prune settles it now");
        }
    }
}

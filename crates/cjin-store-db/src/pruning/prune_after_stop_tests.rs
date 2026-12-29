// codechi:test zit
use crate::opening::open_store::open_store;
use super::prune_after_stop::prune_after_stop;
use ccsrv_db::OpenMode;
use cjin_store::{Live, Prune, Unusable};

#[test]
fn a_fault_latch_refuses_pruning() {
    let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "prune", "prune", OpenMode::Write).unwrap();
    db.3.mark(Unusable::new("fault"));
    assert_eq!(prune_after_stop(&db, &request), Err("store unusable for this call: fault".into()));
}

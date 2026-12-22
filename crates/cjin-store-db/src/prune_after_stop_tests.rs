use super::{open_store, prune_after_stop::prune_after_stop};
use ccsrv_db::OpenMode;
use cjin_store::{Live, Prune, Unusable};

#[test]
fn only_a_budget_latch_allows_pruning() {
    let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    for (budget, expected) in [(true, Ok(())), (false, Err("store unusable for this call: fault".into()))] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "prune", OpenMode::Write).unwrap();
        if budget {
            db.3.mark_budget(Unusable::new("budget"));
        } else {
            db.3.mark(Unusable::new("fault"));
        }
        assert_eq!(prune_after_stop(&db, &request), expected, "budget={budget}");
    }
}

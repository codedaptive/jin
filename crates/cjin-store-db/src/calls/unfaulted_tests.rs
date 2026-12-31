// codechi:test zit
use crate::opening::open_store::open_store;
use ccsrv_db::OpenMode;
use cjin_store::Unusable;

#[test]
fn unfaulted() {
    for (latch, expected) in [
        ("none", Ok(())),
        ("budget", Ok(())),
        ("fault", Err("store unusable for this call: fault".to_string())),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "unfaulted", "unfaulted", OpenMode::Write).unwrap();
        match latch {
            "budget" => { db.3.mark_budget(Unusable::new("budget")); }
            "fault" => { db.3.mark(Unusable::new("fault")); }
            _ => {}
        }
        assert_eq!(db.unfaulted(), expected, "{latch}");
    }
}

use crate::matching_inventory;
use cjin_rows::{Row, WT};
use cjin_store::{History, Inventories};
use store_memory::Memory;

#[test]
fn newest_failing_inventory_wins_over_key_order() {
    let db = Memory::default();
    let rows = [Row::new(WT, "a/x.py", "1")];
    for (key, failure) in [("a-old", "1:old failure"), ("z-new", "1:new failure")] {
        db.save_failed_inventory("py:a", key, &rows, failure).unwrap();
        db.save_feedback(
            "listing",
            &["py:a".into(), "failed".into(), key.into()],
            &format!("py:a\tcode\t{failure}\t\t\t{key}"),
        ).unwrap();
    }
    let found = matching_inventory(&db, "py:a", &|_| "1".into()).unwrap().unwrap();
    assert_eq!(found.key, "z-new");
    assert_eq!(found.failure.as_deref(), Some("1:new failure"));
}

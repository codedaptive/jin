use crate::matching_listing;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use store_memory::Memory;

#[test]
fn matching_listing_excludes_failures_and_stale_reads() {
    let mut failures = Vec::new();
    for (name, failed, current, expected) in [
        ("matching ok", false, "1", Some("key")),
        ("matching failed", true, "1", None),
        ("stale ok", false, "2", None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let rows = [Row::new(WT, "a/x.py", "1")];
            if failed {
                db.save_failed_inventory("py:a", "key", &rows, "1:collection failed").unwrap();
            } else {
                db.save_inventory_needing("py:a", "key", &rows, &[], &[], None, &[]).unwrap();
            }
            let found = matching_listing(&db, "py:a", &|_| current.into()).unwrap();
            assert_eq!(found.as_ref().map(|inventory| inventory.key.as_str()), expected);
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    for (name, failed_key, ok_key) in [
        ("failed first", "a", "b"),
        ("ok first", "b", "a"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let db = Memory::default();
            db.save_failed_inventory("py:a", failed_key, &[Row::new(WT, "a/x.py", "1")], "1:collection failed").unwrap();
            db.save_inventory_needing("py:a", ok_key, &[Row::new(WT, "a/x.py", "1"), Row::new(WT, "a/y.py", "1")], &[], &[], None, &[]).unwrap();
            let found = crate::matching_inventory(&db, "py:a", &|_| "1".into()).unwrap().unwrap();
            assert_eq!(found.failure.as_deref(), Some("1:collection failed"));
            assert!(matching_listing(&db, "py:a", &|_| "1".into()).unwrap().is_none());
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

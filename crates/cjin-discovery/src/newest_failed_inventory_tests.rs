use crate::{newest_failed_inventory, KeptListing};
use cjin_rows::{Row, WT};
use cjin_store::StoredInventory;

#[test]
fn only_matching_failures_with_a_local_note_outrank_the_first_unnoted_failure() {
    let failed = |key: &str| StoredInventory {
        key: key.into(), rows: vec![Row::new(WT, "x.py", "1")], tests: vec![], ignored: vec![],
        needs_features: None, failure: Some(format!("1:{key}")), test_files: vec![],
    };
    let inventories = vec![
        StoredInventory { failure: None, ..failed("clean") },
        StoredInventory { rows: vec![], ..failed("empty") },
        StoredInventory { rows: vec![Row::new(WT, "x.py", "2")], ..failed("stale") },
        failed("z"), failed("a"),
    ];
    let notes = [("py:a", "clean"), ("py:a", "empty"), ("py:a", "stale"), ("py:b", "a")]
        .map(|(source, key)| KeptListing {
            source: source.into(), code: "code".into(), why: "failed".into(), roles: None, free: None, key: Some(key.into()),
        });
    for (source, hash, expected) in [("py:a", "1", Some("z")), ("py:b", "1", Some("a")), ("py:a", "3", None)] {
        let found = newest_failed_inventory(inventories.clone(), &notes, source, &|_| hash.into());
        assert_eq!(found.map(|inv| inv.key).as_deref(), expected, "{source} {hash}");
    }
}

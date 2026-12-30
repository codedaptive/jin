use super::PendingListing;
use crate::{StoredInventory, UnsettledBuildReads, UnsettledBuildWrites, UnsettledListing, UnsettledListingOutcome};
use cjin_rows::{Row, WT};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn keeps_a_listed_or_failed_listing_with_its_reads_and_run_end() {
    let rows = vec![Row::new(WT, "Cargo.toml", "v2")];
    let tests = vec!["new".to_string()];
    let ignored = vec!["skip".to_string()];
    let files = vec![("new".to_string(), "new.rs".to_string())];
    let features = [("new".to_string(), "feature".to_string())].into();
    let listed = StoredInventory {
        key: "key".into(), rows: rows.clone(), tests: tests.clone(), ignored: ignored.clone(),
        needs_features: Some([("new".into(), "feature".into())].into()), failure: None, test_files: files.clone(),
    };
    let failed = StoredInventory {
        key: "key".into(), rows: rows.clone(), tests: vec![], ignored: vec![],
        needs_features: None, failure: Some("compiler failed".into()), test_files: vec![],
    };
    for (name, outcome, expected) in [
        (
            "listed",
            UnsettledListingOutcome::Listed {
                tests: &tests, ignored: &ignored, needs_features: Some(&features), test_files: &files,
            },
            listed,
        ),
        ("failed", UnsettledListingOutcome::Failed { failure: "compiler failed" }, failed),
    ] {
        let ended_at = UNIX_EPOCH + Duration::from_secs(1_800_000_002);
        let outputs = ["out.rs".to_string()];
        let listing = UnsettledListing {
            source: "cargo:root", key: "key", rows: &rows, ended_at, outcome,
            build_reads: &[UnsettledBuildReads { unit: "cargo:root", artifact: "lib", rows: &rows }],
            build_writes: &[UnsettledBuildWrites { unit: "cargo:root", files: &outputs }],
        };
        let kept = PendingListing::of(listing, "one".into());
        assert_eq!(
            (kept.builds.ended_at, kept.builds.reads[0].1.as_str(), kept.builds.writes[0].0.as_str()),
            (ended_at, "lib", "cargo:root"),
            "{name}"
        );
        assert_eq!((kept.source.as_str(), kept.id.as_str()), ("cargo:root", "one"), "{name}");
        assert_eq!(kept.ended_ms, 1_800_000_002_000, "{name}");
        assert!(kept.inventory == expected, "{name}");
    }
}

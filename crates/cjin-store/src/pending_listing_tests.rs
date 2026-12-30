use super::PendingListing;
use crate::{Finding, StoredInventory, UnsettledBuildReads, UnsettledBuildWrites, UnsettledListing};
use crate::{UnsettledListingNote, UnsettledListingOutcome};
use cjin_rows::{Row, WT};
use std::time::{Duration, Instant, UNIX_EPOCH};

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
            source: "cargo:root", key: "key", rows: &rows, ended_at, ended_monotonic: Instant::now(),
            outcome: Some(outcome), note: None,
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
        assert!(kept.inventory == Some(expected), "{name}");
        assert!(kept.note_finding().is_none(), "{name}");
    }
}

#[test]
fn keeps_a_note_only_listing_as_owned_feedback_without_an_inventory() {
    let mut identity = vec!["cargo:root".to_string()];
    let mut message = "new note".to_string();
    let kept = PendingListing::of(
        UnsettledListing {
            source: "cargo:root", key: "key", rows: &[], ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(),
            outcome: None, note: Some(UnsettledListingNote { identity: &identity, message: &message }),
            build_reads: &[], build_writes: &[],
        },
        "one".into(),
    );
    identity.clear();
    message.clear();
    assert!(kept.inventory.is_none());
    let Some(Finding::Feedback { kind, tests, message }) = kept.note_finding() else {
        panic!("a staged note is a feedback finding");
    };
    assert_eq!((kind, tests, message.as_str()), ("listing", &["cargo:root".to_string()][..], "new note"));
}

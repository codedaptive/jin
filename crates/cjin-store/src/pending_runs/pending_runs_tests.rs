use crate::{PendingRuns, SavedRun, StagedRun, UnsettledListing, UnsettledListingOutcome, UnsettledRun};
use std::time::{Duration, UNIX_EPOCH};

pub(super) fn stage(pending: &mut PendingRuns, root: &str, elapsed: Duration, count: usize) -> StagedRun {
    let runs: Vec<_> = (0..count)
        .map(|_| SavedRun {
            test: "a", key: "k", rows: &[], duration_ms: None, platform: "macos", outcome: "pass",
            reason: None, output: "", caller: "me", group: None,
        })
        .collect();
    pending.stage_run(
        UnsettledRun {
            runs: &runs, ended_at: UNIX_EPOCH + elapsed, runner: "cargo", root,
            tools: &[], files: &[], replaced: &[], kept: &[], build_reads: &[], build_writes: &[],
        },
        None,
    )
}

pub(super) fn list(pending: &mut PendingRuns, source: &str, elapsed: Duration) -> String {
    pending.stage_listing(UnsettledListing {
        source, key: "k", rows: &[], ended_at: UNIX_EPOCH + elapsed,
        outcome: Some(UnsettledListingOutcome::Failed { failure: "no" }), note: None,
        build_reads: &[], build_writes: &[],
    })
}

fn roots(pending: &PendingRuns) -> Vec<&str> {
    pending.batches().iter().map(|batch| batch.root.as_str()).collect()
}

#[test]
fn only_distinct_result_ids_are_marked_as_staged() {
    let mut pending = PendingRuns::default();
    let staged_run = stage(&mut pending, "one", Duration::from_secs(1), 2);
    let ids = &staged_run.result_ids;
    let listing = list(&mut pending, "cargo:one", Duration::from_secs(1));
    let batch = &pending.batches()[0];
    assert_eq!((ids.len(), &batch.id, &batch.ids), (2, &staged_run.id, ids));
    assert_ne!(ids[0], ids[1]);
    assert_eq!(pending.listings()[0].id, listing);
    let ordinary = "0000000000000001-00000002-0000000000000003";
    for (name, id, staged) in [
        ("first result", ids[0].as_str(), true),
        ("second result", ids[1].as_str(), true),
        ("run owner", staged_run.id.as_str(), false),
        ("listing", listing.as_str(), false),
        ("ordinary result", ordinary, false),
    ] {
        assert_eq!(PendingRuns::is_staged_id(id), staged, "{name}");
    }
}

#[test]
fn keeps_runs_and_listings_in_run_end_order() {
    let mut pending = PendingRuns::default();
    for (name, elapsed) in [
        ("late", Duration::from_secs(3)),
        ("sub-ms late", Duration::from_nanos(2_000_000_900)),
        ("early", Duration::from_secs(1)),
        ("late again", Duration::from_secs(3)),
        ("sub-ms early", Duration::from_nanos(2_000_000_100)),
        ("sub-ms early again", Duration::from_nanos(2_000_000_100)),
        ("middle", Duration::from_secs(2)),
    ] {
        stage(&mut pending, name, elapsed, 1);
        list(&mut pending, name, elapsed);
    }
    let expected = ["early", "middle", "sub-ms early", "sub-ms early again", "sub-ms late", "late", "late again"];
    assert_eq!(roots(&pending), expected);
    assert_eq!(pending.listings().iter().map(|listing| listing.source.as_str()).collect::<Vec<_>>(), expected);
}

#[test]
fn withdraws_the_whole_run_of_the_named_owner_and_leaves_the_others() {
    let mut pending = PendingRuns::default();
    stage(&mut pending, "first", Duration::from_secs(1), 2);
    let second = stage(&mut pending, "second", Duration::from_secs(2), 2);
    let empty = stage(&mut pending, "empty", Duration::from_secs(3), 0);
    assert!(empty.result_ids.is_empty());
    for (name, id, left) in [
        ("unknown", "unknown", &["first", "second", "empty"][..]),
        ("a result id", second.result_ids[0].as_str(), &["first", "second", "empty"][..]),
        ("owner", second.id.as_str(), &["first", "empty"][..]),
        ("owner without results", empty.id.as_str(), &["first"][..]),
    ] {
        pending.withdraw_run(id);
        assert_eq!(roots(&pending), left, "{name}");
    }
}

#[test]
fn withdraws_only_the_named_listing() {
    let mut pending = PendingRuns::default();
    let removed = list(&mut pending, "removed", Duration::from_secs(1));
    list(&mut pending, "kept", Duration::from_secs(2));
    pending.withdraw_listing(&removed);
    assert_eq!(pending.listings().len(), 1);
    assert_eq!(pending.listings()[0].source, "kept");
}

#[test]
fn stays_active_once_anything_was_staged() {
    let mut runs = PendingRuns::default();
    assert!(!runs.active());
    let staged = stage(&mut runs, "one", Duration::from_secs(1), 1);
    runs.withdraw_run(&staged.id);
    assert!(runs.active());
    let mut listings = PendingRuns::default();
    let id = list(&mut listings, "one", Duration::from_secs(1));
    listings.withdraw_listing(&id);
    assert!(listings.active());
}

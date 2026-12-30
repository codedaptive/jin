use crate::{PendingRuns, SavedRun, StagedRun, UnsettledListing, UnsettledListingOutcome, UnsettledRun};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub(super) fn stage(
    pending: &mut PendingRuns, root: &str, wall_secs: u64, ended_monotonic: Instant, count: usize,
) -> StagedRun {
    let runs: Vec<_> = (0..count)
        .map(|_| SavedRun {
            test: "a", key: "k", rows: &[], duration_ms: None, platform: "macos", outcome: "pass",
            reason: None, output: "", caller: "me", group: None,
        })
        .collect();
    pending.stage_run(
        UnsettledRun {
            runs: &runs, ended_at: UNIX_EPOCH + Duration::from_secs(wall_secs), ended_monotonic, runner: "cargo", root,
            tools: &[], files: &[], replaced: &[], kept: &[], build_reads: &[], build_writes: &[],
        },
        None,
    )
}

pub(super) fn list(pending: &mut PendingRuns, source: &str, wall_secs: u64, ended_monotonic: Instant) -> String {
    pending.stage_listing(UnsettledListing {
        source, key: "k", rows: &[], ended_at: UNIX_EPOCH + Duration::from_secs(wall_secs), ended_monotonic,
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
    let end = Instant::now();
    let staged_run = stage(&mut pending, "one", 1, end, 2);
    let ids = &staged_run.result_ids;
    let listing = list(&mut pending, "cargo:one", 1, end);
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
    let early = Instant::now();
    let middle = early + Duration::from_secs(1);
    let late = early + Duration::from_secs(2);
    for (name, wall_secs, measured) in [
        ("late", 2, late),
        ("sub-ms late", 3, middle + Duration::from_nanos(900)),
        ("early", 7, early),
        ("late again", 1, late),
        ("sub-ms early", 5, middle + Duration::from_nanos(100)),
        ("sub-ms early again", 4, middle + Duration::from_nanos(100)),
        ("middle", 6, middle),
    ] {
        stage(&mut pending, name, wall_secs, measured, 1);
        list(&mut pending, name, wall_secs, measured);
    }
    let expected = ["early", "middle", "sub-ms early", "sub-ms early again", "sub-ms late", "late", "late again"];
    assert_eq!(roots(&pending), expected);
    assert_eq!(pending.listings().iter().map(|listing| listing.source.as_str()).collect::<Vec<_>>(), expected);
}

#[test]
fn withdraws_the_whole_run_of_the_named_owner_and_leaves_the_others() {
    let mut pending = PendingRuns::default();
    let first = Instant::now();
    stage(&mut pending, "first", 1, first, 2);
    let second = stage(&mut pending, "second", 2, first + Duration::from_secs(1), 2);
    let empty = stage(&mut pending, "empty", 3, first + Duration::from_secs(2), 0);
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
    let first = Instant::now();
    let removed = list(&mut pending, "removed", 1, first);
    list(&mut pending, "kept", 2, first + Duration::from_secs(1));
    pending.withdraw_listing(&removed);
    assert_eq!(pending.listings().len(), 1);
    assert_eq!(pending.listings()[0].source, "kept");
}

#[test]
fn stays_active_once_anything_was_staged() {
    let mut runs = PendingRuns::default();
    assert!(!runs.active());
    let end = Instant::now();
    let staged = stage(&mut runs, "one", 1, end, 1);
    runs.withdraw_run(&staged.id);
    assert!(runs.active());
    let mut listings = PendingRuns::default();
    let id = list(&mut listings, "one", 1, end);
    listings.withdraw_listing(&id);
    assert!(listings.active());
}

use super::pending_runs_tests::{list, stage};
use crate::{PendingPublication, PendingRuns};
use std::time::{Duration, Instant};

fn published(pending: &PendingRuns) -> Vec<&str> {
    pending
        .publication_order()
        .map(|next| match next {
            PendingPublication::Run(at) => pending.batches()[at].root.as_str(),
            PendingPublication::Listing(at) => pending.listings()[at].source.as_str(),
        })
        .collect()
}

#[test]
fn publishes_runs_and_listings_in_run_end_then_stage_order() {
    let mut pending = PendingRuns::default();
    assert_eq!(published(&pending), Vec::<&str>::new());
    let first = Instant::now();
    let second = first + Duration::from_secs(1);
    stage(&mut pending, "run late", 2, first + Duration::from_secs(2), 1);
    list(&mut pending, "listing tie first", 6, second);
    let withdrawn_run = stage(&mut pending, "run tie second", 5, second, 1);
    stage(&mut pending, "run tie first", 8, first, 0);
    let withdrawn_listing = list(&mut pending, "listing tie second", 7, first);
    stage(&mut pending, "run sub-ms late", 3, second + Duration::from_nanos(900), 1);
    list(&mut pending, "listing sub-ms early", 4, second + Duration::from_nanos(100));
    list(&mut pending, "listing last", 1, first + Duration::from_secs(3));
    assert_eq!(published(&pending), [
        "run tie first", "listing tie second", "listing tie first", "run tie second",
        "listing sub-ms early", "run sub-ms late", "run late", "listing last",
    ]);
    pending.withdraw_run(&withdrawn_run.id);
    pending.withdraw_listing(&withdrawn_listing);
    assert_eq!(published(&pending), [
        "run tie first", "listing tie first", "listing sub-ms early", "run sub-ms late", "run late", "listing last",
    ]);
}

use super::listing_ended::listing_ended;
use cjin_cases::ToolFault;
use cjin_runner::{ListingError, MetFault};
use std::time::Instant;

#[test]
fn own_deadline_among_listing_faults() {
    let fault = |reason: &str| MetFault {
        fault: ToolFault::new(reason, "retry"), cause: "listing-timeout".into(), met: Instant::now(),
    };
    let mut failed = Vec::new();
    for (reason, ended) in [("listing-timeout", true), ("build-timeout", true), ("tool-failed", false)] {
        if listing_ended(&ListingError::Pending {
            message: "listing failed".into(), tracer_reason: None, tests: vec![], stop: None,
            faults: vec![fault("internal"), fault(reason)], unkept: None,
        }) != ended {
            failed.push(reason);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

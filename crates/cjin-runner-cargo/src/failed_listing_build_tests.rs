// codechi:test zut
use crate::call_store::fixture::with_reads;
use cjin_runner::{ListingError, MetFault, StepFault};
use std::time::{Instant, SystemTime};

#[test]
fn failed_listing_build_names_the_root_not_listed_when_a_file_changed() {
    with_reads(Ok(None), |cargo| {
        let since = Instant::now();
        let failure = StepFault::Tool(MetFault::new("cargo", "cargo build", "failed", "tool-failed", since));
        cargo.build_changes.lock().unwrap().insert("r".into(), (failure.clone(), "src/lib.rs".into()));
        assert_eq!(cargo.failed_listing_build("r", SystemTime::now(), since, failure), ListingError::Pending {
            message: "src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known.".into(),
            changed: Some("src/lib.rs".into()), tests: Vec::new(), stop: None, fault: None, tracer_fault: false,
        });
    });
}

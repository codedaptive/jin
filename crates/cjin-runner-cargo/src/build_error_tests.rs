// codechi:test zut
use super::BuildError;
use cjin_runner::{ListingError, RunError};

#[test]
fn build_errors_for_runs_and_listings() {
    let bound = "the Cargo build was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    for (error, expected_run, expected_message, failed) in [
        (BuildError::Changed("input changed".into()), RunError::Pending {
            message: "input changed".into(), fault: None, tracer_fault: false, tree_changed: true,
            retry_on_change: None, reads: vec![],
        }, "input changed", false),
        (BuildError::Listing(ListingError::Failed { message: "build failed".into(), reads: vec![] }),
            RunError::Fatal("build failed".into()), "build failed", true),
        (BuildError::from(bound.to_owned()), RunError::Bounded { message: bound.into(), kept: vec![] }, bound, false),
    ] {
        assert_eq!(RunError::from(error.clone()), expected_run, "{expected_message}");
        match (ListingError::from(error), failed) {
            (ListingError::Failed { message, reads }, true) if reads.is_empty() => assert_eq!(message, expected_message),
            (ListingError::Pending { message, tracer_fault: false, tests }, false) if tests.is_empty() => assert_eq!(message, expected_message),
            (other, _) => panic!("{expected_message}: {other:?}"),
        }
    }
}

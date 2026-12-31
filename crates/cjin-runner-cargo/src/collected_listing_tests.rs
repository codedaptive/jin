use crate::call_store::fixture::with_reads;
use cjin_runner::{ListingError, MetFault, StepFault};
use std::time::{Duration, Instant, SystemTime};

#[path = "collected_listing_evidence_tests.rs"]
mod evidence_tests;

#[test]
fn inputs_unknown_keeps_the_full_tracer_reason_and_message() {
    let message = "inputs are unknown\nfirst detail\nsecond detail";
    let tests = vec!["cargo:r/test/example::works".to_string()];
    let error = super::inputs_unknown(message.to_string(), tests.clone());
    let ListingError::Pending { message: actual, tracer_reason, tests: actual_tests, .. } = error
        else { panic!("{error:?}") };
    assert_eq!(actual, message);
    assert_eq!(tracer_reason.as_deref(), Some(message));
    assert_eq!(actual_tests, tests);
}

#[test]
fn a_prebuild_belongs_to_its_listing_but_an_earlier_fault_is_carried() {
    let first = Instant::now();
    let build = first + Duration::from_secs(1);
    let now = build + Duration::from_secs(1);
    for (prebuilt, when, carried) in [(true, first, true), (true, build, false), (true, now, false), (false, build, true)] {
        with_reads(Ok(None), |cargo| {
            let met = MetFault::new("cargo", "cargo build", "failed", "tool-failed", when);
            let failure = StepFault::Tool(met.clone());
            if prebuilt {
                cargo.build_started.lock().unwrap().insert("r".into(), build);
            }
            cargo.build_changes.lock().unwrap().insert("r".into(), (failure.clone(), "src/lib.rs".into()));
            let since = cargo.listing_since("r", now);
            assert_eq!(since, if prebuilt { build } else { now });
            assert_eq!(cargo.listing_since("r", now), now);
            assert_eq!(cargo.listing_since("other", now), now);
            let error = cargo.failed_listing_build("r", SystemTime::now(), since, failure);
            let ListingError::Pending { unkept, message, faults, stop: None, tracer_reason: None, .. } = error
                else { panic!("{error:?}") };
            assert_eq!(unkept, Some(cjin_runner::Unkept::Changed("src/lib.rs".into())));
            assert!(message.starts_with("src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known."));
            assert!(!message.contains("cargo: cargo build: failed"));
            assert_eq!(faults, if carried { vec![met] } else { vec![] });
        });
    }
}

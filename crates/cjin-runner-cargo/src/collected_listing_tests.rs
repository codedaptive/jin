use crate::call_store::fixture::with_reads;
use cjin_runner::{ListingError, MetFault, RunFault, StepFault, StopKind};
use std::time::{Duration, Instant, SystemTime};

#[test]
fn harness_failure_classifies_listing_failures() {
    for (name, fault, tests, expected) in [
        ("empty", RunFault::Failed("1:x".into()), vec![], ListingError::Fatal("1:x".into())),
        ("stopped", RunFault::Stopped(StopKind::Ended, "m".into()), vec!["a::t".into()],
            ListingError::Pending { message: "m".into(), stop: Some(StopKind::Ended), tests: vec!["a::t".into()],
                tracer_fault: false, fault: None, changed: None }),
        ("partial", RunFault::Failed("1:x".into()), vec!["a::t".into()], ListingError::Fatal("1:x".into())),
    ] {
        assert_eq!(super::harness_failure(StepFault::Run(fault), &tests), expected, "{name}");
    }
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
            let ListingError::Pending { changed, message, fault, stop: None, tracer_fault: false, .. } = error
                else { panic!("{error:?}") };
            assert_eq!(changed.as_deref(), Some("src/lib.rs"));
            assert!(message.starts_with("src/lib.rs changed while r's listing was built; r is not listed, and how many tests are left is not yet known."));
            assert_eq!(message.ends_with("\ncargo: cargo build: failed"), carried);
            assert_eq!(fault, carried.then_some(met));
        });
    }
}

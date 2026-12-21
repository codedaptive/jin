// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingCall, ListingError, Runner};
use cjin_runner_pytest::Pytest;
use cjin_tracer::Traced;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

#[test]
fn list_collected_uses_the_listing_end_before_the_invocation_bound() {
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(300));
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["sample".into()], program: None }],
        ..Default::default()
    };
    let tracer = Fake::new([Traced { code: None, over_limit: true, ..Default::default() }]);
    let ctx = Execution { config: &config, tracked: &BTreeSet::new(), evaluator: &evaluator, state: &state, tracer: &tracer, events: None };
    let error = Pytest::new(ctx).list_collected(&ListingCall {
        runner: &config.runners[0], root: "sample", end: Instant::now() + Duration::from_secs(30),
    }).err().expect("listing should fail");
    let ListingError::Fatal(message) = error else { panic!("expected Fatal, got {error:?}") };
    assert!(message.starts_with("4:Listing sample was stopped at the "), "{message}");
    assert!(message.contains("listing-timeout"), "{message}");
    assert!(!cjin_runner::at_bound(&message), "{message}");
    let calls = tracer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert!((Duration::from_secs(25)..=Duration::from_secs(30)).contains(&calls[0].limit), "{:?}", calls[0].limit);
}

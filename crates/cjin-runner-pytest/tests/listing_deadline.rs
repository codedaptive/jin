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
fn list_collected_stops_at_its_own_deadline_without_an_invocation_bound() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["sample".into()], program: None }],
        ..Default::default()
    };
    for (label, seconds, minimum, maximum, expected_calls) in [
        ("far", 3600, 359, 360, 1),
        ("near", 20, 18, 20, 1),
        ("expired", 0, 0, 0, 0),
    ] {
        let tracer = Fake::new([Traced { code: None, over_limit: true, ..Default::default() }]);
        let ctx = Execution { config: &config, tracked: &BTreeSet::new(), evaluator: &evaluator, state: &state, tracer: &tracer, events: None };
        let error = Pytest::new(ctx).list_collected(&ListingCall {
            runner: &config.runners[0], root: "sample", end: Instant::now() + Duration::from_secs(seconds),
        }).err().expect("listing should fail");
        let ListingError::Fatal(message) = error else { panic!("{label}: expected Fatal, got {error:?}") };
        assert!(message.starts_with("4:Listing sample was stopped at the "), "{label}: {message}");
        assert!(message.contains("listing-timeout"), "{label}: {message}");
        assert!(!cjin_runner::at_bound(&message), "{label}: {message}");
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls.len(), expected_calls, "{label}");
        if let Some(call) = calls.first() {
            assert!((Duration::from_secs(minimum)..=Duration::from_secs(maximum)).contains(&call.limit), "{label}: {:?}", call.limit);
        }
    }
}

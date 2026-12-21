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
fn list_collected_names_the_configured_build_limit() {
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(3));
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["sample".into()], program: None }],
        ..Default::default()
    };
    for (bounded, seconds) in [(false, 3), (true, 3600)] {
        if bounded {
            cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(1));
        }
        let tracer = Fake::new([Traced { code: None, over_limit: true, ..Default::default() }]);
        let ctx = Execution { config: &config, tracked: &BTreeSet::new(), evaluator: &evaluator, state: &state, tracer: &tracer, events: None };
        let error = Pytest::new(ctx).list_collected(&ListingCall {
            runner: &config.runners[0], root: "sample", end: Instant::now() + Duration::from_secs(seconds),
        }).err().expect("listing should fail");
        if bounded {
            let message = match error {
                ListingError::Pending { message, .. } | ListingError::Fatal(message) => message,
            };
            assert_eq!(message, "Listing sample was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.");
        } else {
            let ListingError::Fatal(message) = error else { panic!("expected Fatal, got {error:?}") };
            assert!(message.starts_with("4:Listing sample was stopped at the 3 s deadline, with every process it started."), "{message}");
            assert!(message.contains("tool fault: listing-timeout"), "{message}");
        }
    }
}

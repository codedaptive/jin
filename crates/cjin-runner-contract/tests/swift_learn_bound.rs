// codechi:test rit
#![cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, RunFault, Runner, StopKind};
use cjin_runner_swift::Swift;
use cjin_tracer_procio::Procio;
use fake::{config, driver, tree};
use std::time::Instant;

#[test]
fn swift_learn_calls_cut_by_the_bound_remain_pending() {
    cjin_runner::bound_invocation(Instant::now());
    let mut failures = Vec::new();
    for (places, command) in [(false, "describe"), (true, "dump-package")] {
        let tmp = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let tracked = tree(&top, &[("app/Package.swift", "import PackageDescription\n")]);
        let (program, _) = driver(&top, &[], "", "");
        let (config, jin) = config(&["app"], &program);
        let state = top.join("state");
        let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
        let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let ting = ting_fake::Fake::default();
        let runner = Swift::new(ctx, Some(&ting));
        let message = if places {
            match cjin_runner_swift::places(&top, "app", Some(&program), &state) {
                Err(RunFault::Stopped(StopKind::Bound, message)) => Some(message),
                Err(other) => { failures.push(format!("{command}: expected the bound's stop, got {other:?}")); None }
                Ok(_) => { failures.push(format!("{command}: expected an error")); None }
            }
        } else {
            match runner.list(&config, "app") {
                Err(ListingError::Pending { message, stop: Some(StopKind::Bound), .. }) => Some(message),
                Err(other) => { failures.push(format!("{command}: expected pending, got {other:?}")); None }
                Ok(_) => { failures.push(format!("{command}: expected pending, got success")); None }
            }
        };
        if let Some(message) = message {
            if !message.contains(cjin_runner::BOUND_STOP) { failures.push(format!("{command}: missing bound: {message:?}")); }
            if message.starts_with("1:") || message.starts_with("4:") { failures.push(format!("{command}: unexpected prefix: {message:?}")); }
            if !message.contains(command) { failures.push(format!("{command}: missing command: {message:?}")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

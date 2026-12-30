// codechi:test zit
#![cfg(unix)]

#[allow(dead_code)]
#[path = "commands/command_fixture.rs"]
mod command_fixture;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;

use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::WatchedChanges;
use cjin_runner::{Ending, Runner, StopKind, Unkept};
use cjin_runner_cargo::Cargo;
use cjin_tracer::Traced;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use store_memory::Memory;

fn check_cut(late: bool, reported: &str, expected: Option<&str>) {
    let Some(dir) = command_fixture::fixture() else { return };
    let top = dir.join("work");
    let template = command_fixture::template(&dir, "a");
    let (metadata, build) = command_fixture::workspace(&top, "a", &template);
    command_fixture::script(&top.join("rustc"), "echo 'host: test-target'");
    command_fixture::script(&top.join("cargo"), &format!("case \"$*\" in\n{metadata}\n*) exit 1 ;; esac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    command_fixture::cached(&store, &build, &build, |_| vec![]);
    let bound = Instant::now() + Duration::from_secs(30);
    let traced = Traced {
        code: None, over_limit: Some(bound),
        output: format!("running 2 tests\ntest one ... {reported}\ntest two ... "),
        ..Default::default()
    };
    let tracer = command_fixture::BuildTracer::new([build, traced]);
    let mark = AtomicBool::new(false);
    let events = |_| WatchedChanges { late: mark.load(Ordering::SeqCst), ..Default::default() };
    let watcher = legacy_watcher::LegacyWatcher(&events);
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &Default::default(), events: Some(&watcher), tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    tracer_fake::settle(&dir, None);
    runner.prebuild_cargo(&["a".into()]);
    let cases = ["one", "two"].map(|name| TestCase::parse(&format!("r:a/test/suite::{name}"), &config.runners[0]).unwrap());
    mark.store(late, Ordering::SeqCst);
    cjin_runner::bound_invocation(bound);
    let result = runner.run_file(&[&cases[0], &cases[1]]).unwrap_err();
    if late {
        assert!(matches!(result.ending, Ending::Pending { unkept: Some(Unkept::LateReports), .. }), "{result:?}");
    } else {
        assert!(matches!(result.ending, Ending::Bounded { stop: StopKind::Bound, .. }), "{result:?}");
    }
    assert_eq!(result.kept.len(), 2, "{result:?}");
    assert_eq!(result.kept[0].as_ref().map(|run| run.outcome.as_str()), expected, "{result:?}");
    assert!(result.kept[1].is_none(), "{result:?}");
}

#[test]
fn arrived_mark_keeps_the_finished_pass() {
    check_cut(false, "ok", Some("pass"));
}

#[test]
fn late_mark_withholds_the_finished_pass() {
    check_cut(true, "ok", None);
}

#[test]
fn late_mark_keeps_the_reported_failure() {
    check_cut(true, "FAILED", Some("fail"));
}

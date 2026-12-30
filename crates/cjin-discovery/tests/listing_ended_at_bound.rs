// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, StopKind, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

const STOP: &str = "swift listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";

struct Fake(AtomicUsize, bool, Option<cjin_runner::MetFault>);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        match root {
            "a" if self.1 => Err(ListingError::Pending { faults: vec![], message: STOP.into(), tracer_reason: None, tests: vec![], stop: Some(StopKind::Bound), unkept: None }),
            "a" => Ok(Discovery { tests: vec!["s:a/Tests/Example.swift::Example/test".into()], ..Discovery::default() }),
            "b" => Err(ListingError::Pending { faults: self.2.clone().into_iter().collect(), message: STOP.into(), tracer_reason: None, tests: vec![], stop: Some(StopKind::Bound), unkept: None }),
            _ => panic!("unexpected listing of {}", root),
        }
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

struct PrefixedBound(AtomicUsize);

impl Runner for PrefixedBound {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(ListingError::Pending { faults: vec![], message: format!("4:{STOP}"), tracer_reason: None, tests: vec![], stop: Some(StopKind::Bound), unkept: None })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn prefixed_listing_ended_at_bound_keeps_the_bound_message_alone() {
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = PrefixedBound(AtomicUsize::new(0));
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    assert_eq!(refused.stopped, Some(("s:a".to_string(), STOP.to_string(), StopKind::Bound)));
    assert!(refused.faulted.is_empty());
}

#[test]
fn last_listing_ended_at_bound_is_a_stop() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0), false, None);
    let result = discover_picked(&configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 2);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:b".to_string(), STOP.to_string(), StopKind::Bound)));
    assert!(refused.pending.is_empty());
    assert!(refused.met_faults.is_empty());
    assert!(db.inventories_of("s:b").unwrap().is_empty());
    assert_eq!(refused.messages, [format!("s:b: {STOP}")]);
}

#[test]
fn last_listing_ended_at_bound_carries_met_fault() {
    let met = std::time::Instant::now();
    let fault = cjin_runner::MetFault::new("swift", "list", "failed", "tool-missing", met);
    let runner = Fake(AtomicUsize::new(0), false, Some(fault.clone()));
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    assert!(refused.stopped.is_some());
    assert_eq!(refused.met_faults, vec![fault]);
}

#[test]
fn rework3_first_listing_ended_at_bound_keeps_the_bound_message_alone() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0), true, None);
    let result = discover_picked(&configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:a".to_string(), STOP.to_string(), StopKind::Bound)));
}

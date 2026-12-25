// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

const STOP: &str = "swift listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";

struct Fake(AtomicUsize, bool);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        match root {
            "a" if self.1 => Err(ListingError::Pending { message: STOP.into(), tracer_fault: false, tests: vec![] }),
            "a" => Ok(Discovery { tests: vec!["s:a/Tests/Example.swift::Example/test".into()], ignored: vec![], rows: vec![] }),
            "b" => Err(ListingError::Pending { message: STOP.into(), tracer_fault: false, tests: vec![] }),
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

struct FatalBound(AtomicUsize);

impl Runner for FatalBound {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(ListingError::Fatal("4:swift listing was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()))
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn fatal_listing_ended_at_bound_names_the_cut_roots() {
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = FatalBound(AtomicUsize::new(0));
    let (_, _, _, refused) = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &Memory::default(), &|_| false).unwrap();
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:a");
    assert!(!text.starts_with("4:"), "{text}");
    assert!(text.contains("before 2 roots were listed: s:a, s:b"), "{text}");
    assert!(refused.faulted.is_empty());
}

#[test]
fn last_listing_ended_at_bound_is_a_stop() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0), false);
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 2);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.stopped, Some(("s:b".to_string(), format!("{STOP}\nlisting was stopped at the bound --within gave this invocation before 1 root was listed: s:b; it is listed on the next call."))));
    assert!(refused.pending.is_empty());
    assert!(db.inventories_of("s:b").unwrap().is_empty());
    assert_eq!(refused.messages, [format!("s:b: {STOP}")]);
}

#[test]
fn rework3_first_listing_ended_at_bound_names_the_cut_root() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0), true);
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert!(result.is_ok(), "expected discovery to preserve the stop, got {result:?}");
    assert_eq!(runner.0.load(Ordering::SeqCst), 1);
    let (_, _, _, refused) = result.unwrap();
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:a");
    assert!(text.contains("before 2 roots were listed: s:a, s:b"), "{text}");
}

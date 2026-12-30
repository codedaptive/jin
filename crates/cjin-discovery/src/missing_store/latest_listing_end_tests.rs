use crate::MissingStore;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{BuildRecords, Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::cell::Cell;
use std::path::Path;
use std::time::Instant;
use store_memory::Memory;

struct Returning {
    failed: bool,
    returned: Cell<Option<Instant>>,
}

impl Runner for Returning {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.returned.set(Some(Instant::now()));
        if self.failed {
            Err(ListingError::Failed { message: "1:collection failed".into(), reads: vec![] })
        } else {
            Ok(Discovery::default())
        }
    }
    fn take_listing_build_records(&self, _: &str) -> BuildRecords { BuildRecords::default() }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

fn listing_row(failed: bool) {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let runner = Returning { failed, returned: Cell::new(None) };
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    assert_eq!(store.latest_listing_end(), None);
    crate::discover_picked(&configs, &configs, &|_| &runner, &|_| {}, &|_| "v1".into(), &store, &|_| false).unwrap();
    let after = Instant::now();
    let end = store.latest_listing_end().unwrap();
    assert!(runner.returned.get().unwrap() <= end);
    assert!(end <= after);
}

#[test]
fn latest_listing_end_is_sampled_when_a_listing_returns() {
    listing_row(false);
}

#[test]
fn latest_listing_end_is_sampled_when_a_failed_listing_returns() {
    listing_row(true);
}

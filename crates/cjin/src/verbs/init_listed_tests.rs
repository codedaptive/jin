// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub(super) struct NoTing;

impl Ting for NoTing {
    fn ready(&self) -> Result<(), NotReady> { panic!("Ting must not be called") }
    fn await_ready(&self, _: Instant, _: &BTreeSet<String>) -> Result<(), NotReady> { panic!("Ting must not be called") }
    fn check_fresh(&self, _: Instant, _: &BTreeSet<String>) -> Result<(), TingError> { panic!("Ting must not be called") }
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { panic!("Ting must not be called") }
    fn test_listing(&self, _: &BTreeSet<String>) -> Result<TestListing, TingError> { panic!("Ting must not be called") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("Ting must not be called") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("Ting must not be called") }
    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> { panic!("Ting must not be called") }
    fn declared(&self, _: &str) -> Result<Result<Vec<Declaration>, NotReady>, TingError> { panic!("Ting must not be called") }
    fn declared_all(&self, _: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        panic!("Ting must not be called")
    }
    fn mentioned_all(&self, _: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        panic!("Ting must not be called")
    }
}

#[test]
fn listed_in_stops_before_listing_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for case in ["unresolved worktree"] {
        let result = super::listed_in(unresolved(temp.path()), &NoTing, &BTreeSet::new(), &mut Vec::new());
        assert_eq!(result, Err(unresolved_fault()), "{case}");
    }
}

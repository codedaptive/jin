use crate::Fake;
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub struct WithStale {
    pub fake: Fake,
    pub stale: Vec<String>,
}

impl Ting for WithStale {
    fn ready(&self) -> Result<(), NotReady> {
        self.fake.ready()
    }

    fn await_ready(&self, until: Instant, left_out: &BTreeSet<String>) -> Result<(), NotReady> {
        self.fake.await_ready(until, left_out)
    }

    fn check_fresh(&self, until: Instant, left_out: &BTreeSet<String>) -> Result<(), TingError> {
        self.fake.check_fresh(until, left_out)
    }

    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        self.fake.test_files(left_out)
    }

    fn test_listing(&self, _left_out: &BTreeSet<String>) -> Result<TestListing, TingError> {
        Ok(TestListing { files: self.fake.files.clone(), stale: self.stale.clone() })
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        self.fake.reach(changed)
    }

    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError> {
        self.fake.passage(test, zone_paths)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        self.fake.dependents(files, among)
    }

    fn declared(&self, name: &str) -> Result<Result<Vec<Declaration>, NotReady>, TingError> {
        self.fake.declared(name)
    }

    fn declared_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.fake.declared_all(names, under, end)
    }

    fn mentioned_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        self.fake.mentioned_all(names, under, end)
    }
}

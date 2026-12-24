use super::BeforeRun;
use crate::{never_equal, Recorded};
use std::time::SystemTime;

impl BeforeRun {
    pub fn recorded(&self, name: &str, started: SystemTime) -> Recorded<'_> {
        if self.taken >= started {
            return Recorded::Uncomparable;
        }
        match self.hashes.get(name) {
            None => Recorded::Missing,
            Some(hash) if never_equal(hash) => Recorded::Uncomparable,
            Some(hash) => Recorded::Hash(hash),
        }
    }
}

#[cfg(test)]
#[path = "before_run_recorded_tests.rs"]
mod before_run_recorded_tests;

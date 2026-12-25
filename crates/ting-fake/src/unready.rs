use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Unready {
    pub reason: NotReady,
}

impl Ting for Unready {
    fn ready(&self) -> Result<(), NotReady> {
        Err(self.reason.clone())
    }

    fn test_files(&self, _left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn declared(&self, _: &str) -> Result<Result<Vec<Declaration>, NotReady>, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn declared_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn mentioned_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> {
        Err(TingError::NotReady(self.reason.clone()))
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }
}

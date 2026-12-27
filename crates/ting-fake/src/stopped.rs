use cjin_ting::{Declaration, NotReady, Passage, Reach, StopKind, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Stopped {
    pub kind: StopKind,
    pub text: String,
}

impl Ting for Stopped {
    fn ready(&self) -> Result<(), NotReady> {
        Err(NotReady::Stopped(self.kind, self.text.clone(), None))
    }

    fn check_fresh(&self, _: std::time::Instant, _: &BTreeSet<String>) -> Result<(), TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn test_files(&self, _left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn declared_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn mentioned_all(&self, _: &[String], _: &str, _: std::time::Instant) -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> {
        Err(TingError::from(NotReady::Stopped(self.kind, self.text.clone(), None)))
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }
}

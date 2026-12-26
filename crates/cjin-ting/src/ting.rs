use crate::{Declaration, NotReady, Passage, Reach, TestFile, TestListing, TingError};
use std::collections::BTreeSet;

pub trait Ting {
    fn ready(&self) -> Result<(), NotReady> {
        Ok(())
    }

    fn await_ready(
        &self,
        _until: std::time::Instant,
        _left_out: &std::collections::BTreeSet<String>,
    ) -> Result<(), NotReady> {
        self.ready()
    }

    fn check_fresh(&self, _until: std::time::Instant, _left_out: &std::collections::BTreeSet<String>) -> Result<(), TingError> {
        Ok(())
    }
    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError>;
    fn test_listing(&self, left_out: &BTreeSet<String>) -> Result<TestListing, TingError> {
        Ok(TestListing { files: self.test_files(left_out)?, stale: Vec::new() })
    }
    fn reach(&self, changed: &[String]) -> Result<Reach, TingError>;
    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError>;
    fn dependents(&self, _files: &[String], _among: &[String]) -> Result<Reach, TingError> {
        Err(TingError::Other("this Ting cannot list the files that use a file".into()))
    }
    fn declared_all(&self, names: &[String], _under: &str, _end: std::time::Instant)
        -> Result<std::collections::BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        if names.is_empty() {
            return Ok(std::collections::BTreeMap::new());
        }
        Err(TingError::Other("this Ting cannot say where a function is declared".into()))
    }
    fn mentioned_all(&self, names: &[String], under: &str, end: std::time::Instant)
        -> Result<std::collections::BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        Ok(self.declared_all(names, under, end)?.into_iter()
            .map(|(name, found)| (name, found.map(|found| found.into_iter().map(|d| d.path).collect::<Vec<_>>()))).collect())
    }
}

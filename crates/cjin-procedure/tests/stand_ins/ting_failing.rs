// codechi:test rit
use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::cell::Cell;
use std::collections::BTreeMap;

pub struct TingFailing<'a> {
    pub fake: &'a ting_fake::Fake,
    pub failure: Option<&'a (&'static str, usize, TingError)>,
    pub calls: Cell<usize>,
}

impl TingFailing<'_> {
    fn check(&self, method: &str) -> Result<(), TingError> {
        if let Some((_, index, error)) = self.failure.filter(|(name, _, _)| *name == method) {
            let call = self.calls.get();
            self.calls.set(call + 1);
            if call == *index {
                return Err(error.clone());
            }
        }
        Ok(())
    }
}

impl Ting for TingFailing<'_> {
    fn check_fresh(&self) -> Result<(), TingError> {
        self.check("check_fresh")?;
        self.fake.check_fresh()
    }
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        self.check("test_files")?;
        self.fake.test_files()
    }
    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        self.check("reach")?;
        self.fake.reach(changed)
    }
    fn passage(&self, test: &str, paths: &[String]) -> Result<Passage, TingError> {
        self.check("passage")?;
        self.fake.passage(test, paths)
    }
    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        self.fake.dependents(files, among)
    }
    fn declared(&self, name: &str) -> Result<Vec<Declaration>, TingError> {
        self.fake.declared(name)
    }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.fake.declared_all(names, under)
    }
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.fake.mentioned_all(names, under)
    }
}

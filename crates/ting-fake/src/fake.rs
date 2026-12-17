use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;

/// An in-memory index with fixed answers.
#[derive(Default)]
pub struct Fake {
    /// Indexed test files in listing order.
    pub files: Vec<TestFile>,
    /// Reach for each changed file.
    pub reaches: BTreeMap<String, Reach>,
    /// Known routes keyed by test and zone paths.
    pub passages: BTreeMap<(String, Vec<String>), Passage>,
    /// Where each function or method is declared, by its name.
    pub declarations: BTreeMap<String, Vec<Declaration>>,
}

impl Ting for Fake {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        Ok(self.files.clone())
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        let mut result = Reach::default();
        for reach in changed.iter().filter_map(|path| self.reaches.get(path)) {
            result.complete &= reach.complete;
            result.notes.extend(reach.notes.iter().filter(|note| !result.notes.contains(note)).cloned().collect::<Vec<_>>());
            result.stale.extend(reach.stale.iter().filter(|file| !result.stale.contains(file)).cloned().collect::<Vec<_>>());
            for (test, level) in &reach.tests {
                if !reach.uncertain.contains(test) {
                    result.uncertain.remove(test);
                } else if !result.tests.contains_key(test) {
                    result.uncertain.insert(test.clone());
                }
                result.tests.insert(test.clone(), level.clone());
            }
        }
        Ok(result)
    }

    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError> {
        Ok(self.passages.get(&(test.into(), zone_paths.to_vec())).copied().unwrap_or(Passage::CannotSay))
    }

    fn declared(&self, name: &str) -> Result<Vec<Declaration>, TingError> {
        Ok(self.declarations.get(name).cloned().unwrap_or_default())
    }
}

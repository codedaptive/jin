use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

#[derive(Default)]
pub struct Fake {
    pub files: Vec<TestFile>,
    pub reaches: BTreeMap<String, Reach>,
    pub passages: BTreeMap<(String, Vec<String>), Passage>,
    pub declarations: BTreeMap<String, Vec<Declaration>>,
    pub cut_short: BTreeMap<String, String>,
}

impl Ting for Fake {
    fn test_files(&self, _left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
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

    fn declared_all(&self, names: &[String], under: &str, _end: Instant)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        let mut out = BTreeMap::new();
        for name in names {
            out.insert(name.clone(), match self.cut_short.get(name) {
                Some(text) => Err(NotReady::CutShort(text.clone())),
                None => Ok(self.declarations.get(name).into_iter().flatten()
                    .filter(|d| cjin_ting::is_under(&d.path, under)).cloned().collect()),
            });
        }
        Ok(out)
    }
}

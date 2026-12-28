use super::TestBuilds;
use crate::{Record, caches::caches};
use cjin_runner::{cache_choice, commit_exists, is_ancestor};
use std::{fs, path::PathBuf};

impl TestBuilds {
    pub(super) fn cached_build(&self, root: &str) -> Result<Option<(PathBuf, Record)>, cjin_runner::StepFault> {
        let Some(commit) = self.commit.as_deref() else { return Ok(None) };
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let Some(chosen) = cache_choice(commit, &cached, &|name| commit_exists(&self.top, name), &|a, b| is_ancestor(&self.top, a, b))? else {
            return Ok(None);
        };
        let cache = dir.join(&chosen);
        let record = fs::read_to_string(cache.join(".cjin-origin")).ok().and_then(|text| Record::from_json(&text));
        Ok(record.filter(|record| record.commit == chosen).map(|record| (cache, record)))
    }
}

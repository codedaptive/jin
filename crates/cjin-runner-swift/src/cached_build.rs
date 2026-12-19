use super::TestBuilds;
use crate::{Record, caches::caches};
use cjin_runner::{cache_choice, commit_exists, is_ancestor};
use std::{fs, path::PathBuf};

impl TestBuilds {
    pub(super) fn cached_build(&self, root: &str) -> Result<Option<(PathBuf, Record)>, String> {
        let Some(base) = self.base.as_deref() else { return Ok(None) };
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let (chosen, gone) = cache_choice(base, &cached, &|name| commit_exists(&self.top, name), &|a, b| is_ancestor(&self.top, a, b))?;
        for name in &gone {
            cjin_runner::remove_folder(&dir, name);
        }
        let Some(commit) = chosen else { return Ok(None) };
        let cache = dir.join(&commit);
        let record = fs::read_to_string(cache.join(".cjin-origin")).ok().and_then(|text| Record::from_json(&text));
        Ok(record.filter(|record| record.commit == commit).map(|record| (cache, record)))
    }
}

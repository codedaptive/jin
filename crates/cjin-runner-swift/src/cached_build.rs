use super::TestBuilds;
use crate::{Record, cache_choice::cache_choice, caches::caches, is_ancestor::is_ancestor};
use std::{fs, path::PathBuf};

impl TestBuilds {
    pub(super) fn cached_build(&self, root: &str, end: Option<std::time::Instant>) -> Option<(PathBuf, Record)> {
        let base = self.base.as_deref()?;
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let commit = cache_choice(base, &cached, &|a, b| is_ancestor(&self.top, a, b, end))?;
        let cache = dir.join(&commit);
        let record = Record::from_json(&fs::read_to_string(cache.join(".cjin-origin")).ok()?)?;
        (record.commit == commit).then_some((cache, record))
    }
}

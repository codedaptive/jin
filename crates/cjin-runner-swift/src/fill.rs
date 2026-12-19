use super::TestBuilds;
use crate::{Record, cache_choice::cache_choice, caches::caches, is_ancestor::is_ancestor};
use std::{fs, path::Path};

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path) -> Option<Record> {
        let base = self.base.as_deref()?;
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let commit = cache_choice(base, &cached, &|a, b| is_ancestor(&self.top, a, b))?;
        let cache = dir.join(&commit);
        let record = Record::from_json(&fs::read_to_string(cache.join(".cjin-origin")).ok()?)?;
        if record.commit != commit { return None; }
        if cjin_runner::clone_folder(&cache, path, &[".cjin-lock", ".cjin-origin"]).is_err() {
            clear(path);
            return None;
        }
        Some(record)
    }
}

fn clear(path: &Path) {
    for entry in fs::read_dir(path).into_iter().flatten().flatten() {
        if entry.file_name() == ".cjin-lock" { continue; }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = fs::remove_dir_all(entry.path());
        } else {
            let _ = fs::remove_file(entry.path());
        }
    }
}

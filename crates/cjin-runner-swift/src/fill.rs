use super::TestBuilds;
use crate::{Record, caches::caches};
use cjin_runner::{cache_choice, commit_exists, is_ancestor};
use std::{fs, path::Path};

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path) -> Result<Option<Record>, String> {
        let Some(base) = self.base.as_deref() else { return Ok(None) };
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let (chosen, gone) = cache_choice(base, &cached, &|name| commit_exists(&self.top, name), &|a, b| is_ancestor(&self.top, a, b))?;
        for name in &gone {
            cjin_runner::remove_folder(&dir, name);
        }
        let Some(commit) = chosen else { return Ok(None) };
        let cache = dir.join(&commit);
        let Some(record) = fs::read_to_string(cache.join(".cjin-origin")).ok().and_then(|text| Record::from_json(&text)) else {
            return Ok(None);
        };
        if record.commit != commit { return Ok(None); }
        if cjin_runner::clone_folder(&cache, path, &[".cjin-lock", ".cjin-origin"]).is_err() {
            clear(path);
            return Ok(None);
        }
        Ok(Some(record))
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

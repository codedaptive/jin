use super::TestBuilds;
use crate::{Record, cache_choice::cache_choice, caches::caches, is_ancestor::is_ancestor};
use cjin_runner::FILLING;
use std::{fs, io, path::{Path, PathBuf}};

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path) -> io::Result<Option<Record>> {
        let Some((cache, record)) = self.cached_build(root) else { return Ok(None) };
        fs::write(path.join(FILLING), [])?;
        if cjin_runner::clone_folder(&cache, path, &[".cjin-lock", ".cjin-origin"]).is_err() {
            clear(path)?;
            return Ok(None);
        }
        fs::remove_file(path.join(FILLING))?;
        Ok(Some(record))
    }

    fn cached_build(&self, root: &str) -> Option<(PathBuf, Record)> {
        let base = self.base.as_deref()?;
        let dir = self.cache(root);
        let cached: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let commit = cache_choice(base, &cached, &|a, b| is_ancestor(&self.top, a, b))?;
        let cache = dir.join(&commit);
        let record = Record::from_json(&fs::read_to_string(cache.join(".cjin-origin")).ok()?)?;
        (record.commit == commit).then_some((cache, record))
    }
}

pub(super) fn clear(path: &Path) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".cjin-lock" || name == FILLING { continue; }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_file(path.join(FILLING))
}

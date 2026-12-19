use super::{TestBuilds, clear::clear};
use crate::Record;
use cjin_runner::FILLING;
use std::{fs, io, path::Path};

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
}

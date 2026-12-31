use super::TestBuilds;
use crate::Record;
use std::{io, path::Path};

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path, end: Option<std::time::Instant>) -> io::Result<Option<Record>> {
        let Some((cache, record)) = self.cached_build(root, end) else { return Ok(None) };
        if !cjin_runner::fill_marked(path, &[".cjin-lock"], || {
            cjin_runner::clone_folder(&cache, path, &[".cjin-lock", ".cjin-origin"]).is_ok()
        })? {
            return Ok(None);
        }
        Ok(Some(record))
    }
}

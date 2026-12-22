use super::TestBuilds;
use crate::Record;
use std::path::Path;

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path) -> Result<Option<Record>, String> {
        let Some((cache, record)) = self.cached_build(root)? else { return Ok(None) };
        if !cjin_runner::fill_marked(path, &[".cjin-lock"], || {
            cjin_runner::clone_folder(&cache, path, &[".cjin-lock", ".cjin-origin"]).is_ok()
        }).map_err(|e| format!("4:{}: {e}", path.display()))? {
            return Ok(None);
        }
        Ok(Some(record))
    }
}

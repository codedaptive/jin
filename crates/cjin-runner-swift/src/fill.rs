use super::TestBuilds;
use crate::Record;
use std::{fs, path::Path};

impl TestBuilds {
    pub(super) fn fill(&self, root: &str, path: &Path) -> Result<Option<Record>, cjin_runner::StepFault> {
        let Some((cache, record)) = self.cached_build(root)? else { return Ok(None) };
        if !cjin_runner::fill_marked(path, &[], || {
            let out = cache.join("out");
            if !fs::symlink_metadata(&out).is_ok_and(|m| m.is_dir()) {
                return cjin_runner::clone_folder(&cache, path, &[".cjin-origin"]).is_ok();
            }
            let destination = path.join("out");
            cjin_runner::clone_folder(&cache, path, &[".cjin-origin", "out"])
                .and_then(|()| fs::create_dir(&destination))
                .and_then(|()| cjin_runner::clone_folder(&out, &destination, &["ModuleCache.noindex"]))
                .is_ok()
        }).map_err(|e| cjin_runner::MetFault {
            fault: cjin_cases::ToolFault::internal(), cause: format!("{}: {e}", path.display()), met: std::time::Instant::now(),
        })? {
            return Ok(None);
        }
        Ok(Some(record))
    }
}

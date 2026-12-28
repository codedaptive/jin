use super::origin::Origin;
use super::place_copy::place_copy;
use super::Cargo;
use cjin_runner::{caches, commit_met, evicted};
use std::{fs, path::Path};

impl Cargo<'_> {
    pub(super) fn place_cache(&self, workspace: &Path, target: &Path) -> Result<(), cjin_runner::StepFault> {
        let Some(base) = &self.base else { return Ok(()) };
        let top = self.ctx.evaluator.top();
        let commit = commit_met(top, base)?;
        let dir = self.cache_dir(workspace);
        let dest = dir.join(&commit);
        if dir.starts_with(target) {
            return Ok(());
        }
        cjin_runner::sweep_unplaced(&dir);
        if dest.exists() || fs::create_dir_all(&dir).is_err() {
            return Ok(());
        }
        let origin = Origin { commit, top: top.into(), target: target.into() };
        if !place_copy(&dir, &origin, &dest) {
            return Ok(());
        }
        for name in evicted(&caches(&dir), 3) {
            procio::note_removal(&dir.join(&name), procio::remove_folder(&dir, &name));
        }
        Ok(())
    }
}

use super::{origin::Origin, recorded::recorded, sources::Sources, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn place_cache(&self, workspace: &Path, target: &Path, sources: Sources, end: Option<std::time::Instant>) {
        let Some(base) = &self.base else { return };
        let top = self.ctx.evaluator.top();
        let Some(commit) = cjin_runner::commit_of(top, base, end) else { return };
        let dir = self.cache_dir(workspace);
        if dir.starts_with(target) {
            return;
        }
        cjin_runner::sweep_unplaced(&dir);
        if !recorded(&dir.join(&commit)) {
            self.pending.lock().unwrap_or_else(|e| e.into_inner()).insert(
                workspace.into(), Origin { commit, top: top.into(), target: target.into(), sources: Some(sources) },
            );
        }
    }
}

use super::workspace_key::workspace_key;
use super::Cargo;
use std::path::{Path, PathBuf};

impl Cargo<'_> {
    pub(super) fn cache_dir(&self, workspace: &Path) -> PathBuf {
        let rel = workspace.strip_prefix(self.ctx.evaluator.top()).unwrap_or(workspace);
        self.ctx.state.join("cargo-cache").join(workspace_key(&rel.to_string_lossy()))
    }
}

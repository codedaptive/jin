//! The cargo workspace of a package, and its metadata, read once per invocation.

use super::build_cargo::cargo;

use super::Cargo;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The workspace root of the package at `root`: the highest folder from the package up to the worktree's top whose
/// `Cargo.toml` has a `[workspace]` table, else the package itself.
pub(super) fn workspace_of(runner: &Cargo, root: &str) -> PathBuf {
    let mut found = runner.ctx.repo.top.join(root);
    let mut dir = Some(runner.ctx.repo.top.join(root));
    while let Some(d) = dir {
        if std::fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|t| t.lines().any(|l| l.trim() == "[workspace]")) {
            found = d.clone();
        }
        if d == runner.ctx.repo.top {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    found
}

impl Cargo<'_> {
    /// `cargo metadata` for the host platform of the workspace holding `root`, once per workspace per invocation.
    pub fn workspace_meta(&self, root: &str) -> Result<Arc<Value>, String> {
        let workspace = workspace_of(self, root);
        if let Some(meta) = self.metadata.lock().unwrap_or_else(|e| e.into_inner()).get(&workspace) {
            return Ok(meta.clone());
        }
        let manifest = workspace.join("Cargo.toml");
        let host = super::cargo_graph::host_triple(self);
        let text = self.run_command(
            &cargo(),
            &["metadata", "--format-version", "1", "--filter-platform", &host, "--manifest-path", &manifest.to_string_lossy()],
            &self.ctx.repo.top,
        )?;
        let meta: Arc<Value> = Arc::new(serde_json::from_str(&text).map_err(|e| format!("4:cargo metadata: {e}"))?);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace, meta.clone());
        Ok(meta)
    }
}

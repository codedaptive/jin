//! The cargo workspace of a package, and its metadata, read once per invocation.

use super::Cargo;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The workspace root of the package at `root`: the highest folder from the package up to the worktree's top whose
/// `Cargo.toml` has a `[workspace]` table, else the package itself.
pub(super) fn workspace_of(runner: &Cargo, root: &str) -> PathBuf {
    let mut found = runner.ctx.evaluator.top().join(root);
    let mut dir = Some(runner.ctx.evaluator.top().join(root));
    while let Some(d) = dir {
        if std::fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|t| t.lines().any(|l| l.trim() == "[workspace]")) {
            found = d.clone();
        }
        if d == runner.ctx.evaluator.top() {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    found
}

impl Cargo<'_> {
    pub fn workspace_meta(&self, root: &str, end: Option<std::time::Instant>) -> Result<Arc<Value>, String> {
        self.metadata_of(&workspace_of(self, root), end)
    }
}

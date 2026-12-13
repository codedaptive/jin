//! The worktree's tracked files.

use ccvcslib::{GitVcs, Vcs};
use std::collections::BTreeSet;
use std::path::Path;

/// Every tracked path of the worktree at `top`, relative, with `/` separators.
pub fn tracked_paths(top: &Path) -> Result<BTreeSet<String>, String> {
    let entries = GitVcs::default().tracked_entries(top).map_err(|e| format!("tracked files: {e}"))?;
    Ok(entries.into_iter().map(|e| e.path.to_string_lossy().replace('\\', "/")).collect())
}

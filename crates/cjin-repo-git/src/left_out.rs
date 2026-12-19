use ccvcslib::{GitVcs, Vcs, WorkTreeState};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn left_out_files(top: &Path) -> Result<BTreeSet<String>, String> {
    Ok(GitVcs::default()
        .tracked_entries(top)
        .map_err(|e| format!("tracked files: {e}"))?
        .into_iter()
        .filter(|entry| matches!(entry.state, WorkTreeState::LeftOut))
        .map(|entry| entry.path.to_string_lossy().replace('\\', "/"))
        .collect())
}

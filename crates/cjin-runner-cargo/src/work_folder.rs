use super::workspace_key::workspace_key;
use std::path::{Path, PathBuf};

pub(super) fn work_folder(state: &Path, top: &Path, workspace: &Path) -> PathBuf {
    let rel = workspace.strip_prefix(top).unwrap_or(workspace);
    let canonical = top.canonicalize().unwrap_or_else(|_| top.to_owned());
    state.join("cargo-work").join(workspace_key(&format!("{}\n{}", canonical.display(), rel.display())))
}

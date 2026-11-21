use std::path::{Path, PathBuf};

/// The shared directory at the top of the repository: `<repo_root>/validation/tensile`.
pub(super) fn directory_root(repo_root: &Path) -> PathBuf {
    repo_root.join("validation").join("tensile")
}

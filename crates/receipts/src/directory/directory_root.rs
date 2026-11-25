use std::path::{Path, PathBuf};

/// The shared directory relative to the top of the repository, written with `/` as git wants it at a revision.
pub(super) const DIRECTORY: &str = "validation/tensile";

/// The shared directory at the top of the repository: `<repo_root>/validation/tensile`.
pub(crate) fn directory_root(repo_root: &Path) -> PathBuf {
    repo_root.join(DIRECTORY)
}

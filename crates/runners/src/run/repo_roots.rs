//! `repo_roots`: the two forms of a run's top folder that a program path is matched against.
//!
//! No sibling unit tests: it reads the filesystem (canonicalize); proved by `tests/run_check`.

use std::path::{Path, PathBuf};

/// `root` as given and its resolved form (`root` again when it cannot be resolved), for `inside_repo`: a program path
/// may be written from either, as cargo names paths from its own resolved folder (`/private/var` for `/var` on
/// macOS).
pub(crate) fn repo_roots(root: &Path) -> [PathBuf; 2] {
    [root.to_path_buf(), root.canonicalize().unwrap_or_else(|_| root.to_path_buf())]
}

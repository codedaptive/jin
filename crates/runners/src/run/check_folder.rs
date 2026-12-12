use std::path::{Path, PathBuf};

use checks::Check;

pub(crate) fn check_folder(check: &Check, repo_root: &Path) -> PathBuf {
    match Path::new(&check.file).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => repo_root.join(parent),
        _ => repo_root.to_path_buf(),
    }
}

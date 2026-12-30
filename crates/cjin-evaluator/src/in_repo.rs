use std::path::{Path, PathBuf};

pub(super) fn in_repo(path: &Path, top: &Path, real_top: &Result<PathBuf, String>) -> bool {
    path.starts_with(top) || real_top.as_ref().is_ok_and(|real| path.starts_with(real))
}

#[cfg(test)]
#[path = "in_repo_tests.rs"]
mod tests;

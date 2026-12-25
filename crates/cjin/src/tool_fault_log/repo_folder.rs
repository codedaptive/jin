use std::path::{Path, PathBuf};

pub(crate) fn repo_folder(cwd: &Path, has_git: &dyn Fn(&Path) -> bool) -> PathBuf {
    cwd.ancestors().find(|folder| has_git(folder)).unwrap_or(cwd).to_path_buf()
}

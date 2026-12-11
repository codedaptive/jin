use std::path::{Path, PathBuf};

use crate::directory::check_dir;

pub(crate) fn run_log_path(repo_root: &Path, check_id: &str) -> PathBuf {
    check_dir(repo_root, check_id).join("runs.log")
}

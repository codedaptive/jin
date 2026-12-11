use std::path::{Path, PathBuf};

use super::run_log_path;

#[test]
fn the_run_log_sits_in_the_check_folder() {
    assert_eq!(run_log_path(Path::new("/repo"), "unit"), PathBuf::from("/repo/validation/jin/unit/runs.log"));
}

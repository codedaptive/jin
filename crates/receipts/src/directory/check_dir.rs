use std::path::{Path, PathBuf};

use super::{check_folder_name, directory_root};

/// The shared folder of one check's receipts and test lists:
/// `<repo_root>/validation/tensile/<check_folder_name(check_id)>`.
pub fn check_dir(repo_root: &Path, check_id: &str) -> PathBuf {
    directory_root(repo_root).join(check_folder_name(check_id))
}

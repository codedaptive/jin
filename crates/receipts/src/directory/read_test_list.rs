use std::fs;
use std::path::Path;

use super::{check_dir, legacy_check_folder, test_list_name};

/// The names in a check's list `tests-<hash>.txt`, one per line, read from the check's folder or else from its
/// `legacy_check_folder`; `None` when the list is in neither, as after a merge that dropped it.
pub fn read_test_list(repo_root: &Path, check_id: &str, hash: &str) -> Option<Vec<String>> {
    let folder = check_dir(repo_root, check_id);
    let name = test_list_name(hash);
    let text = fs::read_to_string(folder.join(&name))
        .ok()
        .or_else(|| fs::read_to_string(legacy_check_folder(&folder, check_id)?.join(&name)).ok())?;
    Some(text.lines().map(str::to_owned).collect())
}

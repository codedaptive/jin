use std::fs;
use std::path::Path;

use super::{check_dir, test_list_name};

/// The names in a check's list `tests-<hash>.txt`, one per line; `None` when the list is not in the directory,
/// as after a merge that dropped it.
pub fn read_test_list(repo_root: &Path, check_id: &str, hash: &str) -> Option<Vec<String>> {
    let text = fs::read_to_string(check_dir(repo_root, check_id).join(test_list_name(hash))).ok()?;
    Some(text.lines().map(str::to_owned).collect())
}

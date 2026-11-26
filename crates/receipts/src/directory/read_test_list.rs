use std::fs;
use std::path::Path;

use super::{check_folder_names, directory_root, test_list_name};

/// The names in a check's list `tests-<hash>.txt`, one per line. The first of the check's folders that holds it wins
/// (hashed, else legacy: `check_folder_candidates`); a list there that is not UTF-8 gives `None`, and a file that
/// cannot be read counts as not found. `None` too when the list is in none, as after a merge that dropped it.
pub fn read_test_list(repo_root: &Path, check_id: &str, hash: &str) -> Option<Vec<String>> {
    let root = directory_root(repo_root);
    let name = test_list_name(hash);
    let bytes = check_folder_names(check_id)
        .into_iter()
        .find_map(|folder| fs::read(root.join(folder).join(&name)).ok())?;
    let text = String::from_utf8(bytes).ok()?;
    Some(text.lines().map(str::to_owned).collect())
}

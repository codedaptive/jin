//! A folder's member names as one hash.

use cjin_rows::ABSENT;

use std::path::Path;

/// The hash of `dir`'s member names, sorted, leaving out bytecode and cache folders (`__pycache__`,
/// `.pytest_cache`); `-` when it is not a folder.
pub(super) fn list_state(dir: &Path) -> String {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return ABSENT.to_string();
    };
    let mut names: Vec<String> = entries.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    cjin_tree::listing_hash(names.iter())
}

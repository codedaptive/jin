//! Writes a file into a throwaway repository for validation tests.
use std::fs;
use std::path::Path;

/// Writes `text` to `path` under `repo`, making its parent folders first.
pub(crate) fn write(repo: &Path, path: &str, text: &str) {
    let path = repo.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

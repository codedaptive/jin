use std::fs;
use std::path::{Path, PathBuf};

/// The receipt files of one check in a repository: every `*.json` directly under `validation/tensile/<check>/`,
/// sorted ([] when the folder is missing). Test-name lists and signatures beside them are not receipts.
pub fn receipt_files(repo: &Path, check: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(repo.join("validation/tensile").join(check)) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    files
}

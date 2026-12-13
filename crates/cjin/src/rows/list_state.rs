//! A folder's member names as one hash.

use crate::repo::ABSENT;
use sha2::{Digest, Sha256};
use std::path::Path;

/// The hash of `dir`'s member names, sorted, leaving out bytecode and cache folders (`__pycache__`,
/// `.pytest_cache`); `-` when it is not a folder.
pub fn list_state(dir: &Path) -> String {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return ABSENT.to_string();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != "__pycache__" && n != ".pytest_cache")
        .collect();
    names.sort();
    let mut hasher = Sha256::new();
    for name in names {
        hasher.update(name.as_bytes());
        hasher.update([0u8]);
    }
    hasher.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

#![cfg(unix)]
use std::{fs, path::{Path, PathBuf}};

pub fn outside_any_index(scratch: &Path) -> PathBuf {
    let canonical = fs::canonicalize(scratch).unwrap_or_else(|_| scratch.to_path_buf());
    if let Some(holder) = canonical.ancestors().skip(1).find(|folder| fs::symlink_metadata(folder.join(".ccting")).is_ok()) {
        panic!(
            "setup fault: the scratch folder {} sits under {}, which holds a .ccting index; set TMPDIR to a folder with no index above it",
            scratch.display(),
            holder.display(),
        );
    }
    canonical
}

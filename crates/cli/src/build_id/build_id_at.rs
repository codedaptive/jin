//! build_id_at: the build id of the repository at a folder, as the build script makes it. Shared with `build.rs`
//! through `#[path]`; it reaches its siblings (`super::`), declared beside it in both.
use std::fs;
use std::path::{Path, PathBuf};

use super::{build_id_of, files_bytes, git_build_inputs, source_dirs};

/// The id `build_id_of` gives for `root`: what git says of it (`git_build_inputs`), `packaged` (the build's
/// `CCJIN_BUILD_COMMIT`; empty counts as unset), and, only when git gives no head and nothing is packaged,
/// every file under `crates/*/src` (`source_dirs`) and `Cargo.lock` (`files_bytes`). Nothing here fails.
pub fn build_id_at(root: &Path, packaged: Option<&str>) -> String {
    let (head, changes) = git_build_inputs(root);
    build_id_of(head.as_deref(), &changes, packaged, || files_bytes(root, sources(root)))
}

/// Every file under `crates/*/src`, and `Cargo.lock`, relative to `root`.
fn sources(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![PathBuf::from("Cargo.lock")];
    for dir in source_dirs(root) {
        walk(root, &dir, &mut found);
    }
    found
}

fn walk(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            walk(root, &path, found);
        } else if let Ok(relative) = path.strip_prefix(root) {
            found.push(relative.to_path_buf());
        }
    }
}

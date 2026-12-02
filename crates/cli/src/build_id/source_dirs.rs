//! source_dirs: the folders a build's sources are in. Shared with `build.rs` through `#[path]`, so it names nothing
//! from this crate.
use std::fs;
use std::path::{Path, PathBuf};

/// Each `crates/<crate>/src` folder under `root`: what `build_id_at` hashes when there is no git and nothing is
/// packaged, and what `build.rs` watches. The order is the filesystem's; `files_bytes` sorts what is hashed, so the
/// id does not depend on it. A crate with no `src` folder, or no `crates` folder, adds nothing.
pub fn source_dirs(root: &Path) -> Vec<PathBuf> {
    let Ok(crates) = fs::read_dir(root.join("crates")) else { return Vec::new() };
    crates.flatten().map(|entry| entry.path().join("src")).filter(|src| src.is_dir()).collect()
}

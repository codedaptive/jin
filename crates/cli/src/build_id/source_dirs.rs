//! source_dirs: the folders a build's sources are in. Shared with `build.rs` through `#[path]`, so it names nothing
//! from this crate.
use std::fs;
use std::path::{Path, PathBuf};

/// Each `crates/<crate>/src` folder under `root`, in path order: what `build_id_at` hashes when there is no git and
/// what `build.rs` watches. A crate with no `src` folder, or no `crates` folder, adds nothing.
pub fn source_dirs(root: &Path) -> Vec<PathBuf> {
    let Ok(crates) = fs::read_dir(root.join("crates")) else { return Vec::new() };
    let mut dirs: Vec<PathBuf> =
        crates.flatten().map(|entry| entry.path().join("src")).filter(|src| src.is_dir()).collect();
    dirs.sort();
    dirs
}

//! files_bytes: files as the bytes a build id hashes. Shared with `build.rs` through `#[path]`, so it names nothing
//! from this crate.
use std::fs;
use std::path::{Path, PathBuf};

/// Each of `paths` (relative to `root`): its path with `/` between its parts (the same on every OS), a NUL, its
/// contents and a NUL, sorted by path. A file that cannot be read adds its path and empty contents, each followed
/// by a NUL.
pub fn files_bytes(root: &Path, mut paths: Vec<PathBuf>) -> Vec<u8> {
    paths.sort();
    let mut bytes = Vec::new();
    for path in paths {
        let name: Vec<String> = path.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
        bytes.extend(name.join("/").into_bytes());
        bytes.push(0);
        bytes.extend(fs::read(root.join(&path)).unwrap_or_default());
        bytes.push(0);
    }
    bytes
}

//! Traced path normalization and exclusions.
use std::path::{Path, PathBuf};
pub(super) fn canonical(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => std::fs::canonicalize(parent).map_or_else(|_| path.to_path_buf(), |p| p.join(name)),
        _ => path.to_path_buf(),
    }
}

pub(super) fn is_noise(path: &Path, temp: &Path) -> bool {
    let text = path.to_string_lossy();
    path.starts_with(temp)
        || ["/dev/", "/tmp/", "/private/tmp/", "/private/var/folders/", "/var/folders/", "/proc/", "/System/"]
            .iter()
            .any(|p| text.starts_with(p))
        || text.contains("/__pycache__")
        || text.contains("/.pytest_cache")
        || [".cargo/.global-cache", ".cargo/.package-cache", ".cargo/registry/index/", ".cargo/registry/cache/", ".cargo/git/db/"]
            .iter()
            .any(|cargo_state| text.contains(cargo_state))
}

pub(super) fn is_build_output(rel: &str) -> bool {
    let first = rel.split('/').next().unwrap_or("");
    [".git", ".jj", "target"].contains(&first) || rel.contains("/target/")
}

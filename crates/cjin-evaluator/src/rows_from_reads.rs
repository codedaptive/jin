//! Traced path normalization and exclusions.
use std::path::{Path, PathBuf};
pub(super) fn canonical(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => {
            // A removed scratch directory can follow a symlink or ".." in a relative read.
            for dir in parent.ancestors() {
                if let Ok(real) = dir.canonicalize() {
                    return real.join(parent.strip_prefix(dir).unwrap()).join(name);
                }
                if !parent.components().any(|c| c == std::path::Component::ParentDir) {
                    break;
                }
            }
            path.to_owned()
        },
        _ => path.to_path_buf(),
    }
}

/// A worktree can live under the system temp folder. Only a separate scratch folder
/// inside that worktree, or temporary files outside it, should disappear from the trace.
pub(super) fn is_noise(path: &Path, temp: &Path, top: &Path) -> bool {
    let text = path.to_string_lossy();
    let system_temp = ["/tmp/", "/private/tmp/", "/private/var/folders/", "/var/folders/"];
    (path.starts_with(temp) && !top.starts_with(temp))
        || (!path.starts_with(top) && system_temp.iter().any(|p| text.starts_with(p)))
        || ["/dev/", "/proc/", "/System/"].iter().any(|p| text.starts_with(p))
        || text.split('/').any(cjin_tree::python_cache)
        || [".cargo/.global-cache", ".cargo/.package-cache", ".cargo/registry/index/", ".cargo/registry/cache/", ".cargo/git/db/"]
            .iter()
            .any(|cargo_state| text.contains(cargo_state))
}

/// Whether the worktree path `rel` is version control's or Jin's own state (`.git`, `.jj`, Jin 1's `.jin`) or build
/// output (Cargo's `target`, SwiftPM's `.build` and `.swiftpm`): never a row, and never refused as an untracked read.
pub(super) fn is_build_output(rel: &str) -> bool {
    let first = rel.split('/').next().unwrap_or("");
    [".git", ".jj", ".jin", "target"].contains(&first) || rel.contains("/target/")
        || rel.split('/').any(|part| part == ".build" || part == ".swiftpm")
}

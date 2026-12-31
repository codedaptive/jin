use super::git_ignores::git_ignores;
use std::path::{Path, PathBuf};

pub(crate) fn placement(top: &Path, id: &str, end: Option<std::time::Instant>) -> Option<(PathBuf, String)> {
    let git = top.join(".git");
    if git.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Some((git.join("ccjin"), id.to_owned()));
    }
    let build = top.join(".build");
    if build.symlink_metadata().is_ok_and(|m| !m.is_dir()) { return None; }
    let name = format!("ccjin-{id}");
    git_ignores(top, &[format!(".build/{name}"), format!(".build/{name}.lock")], end).then_some((build, name))
}

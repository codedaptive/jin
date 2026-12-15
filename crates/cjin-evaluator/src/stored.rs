//! The rows a result keeps as they were stored.
use cjin_rows::{settled, Row, OUT};
use std::path::{Component, Path, PathBuf};

/// True for a row that keeps its stored hash: a settled row (`cjin_rows::settled`), or a file outside the worktree
/// that no entry of `outside` holds. Tools, packages, compilers and other repositories' source never make a result
/// stale; a declared outside file does.
pub(super) fn kept(row: &Row, outside: &[PathBuf]) -> bool {
    settled(row) || row.kind == OUT && !declared(outside, Path::new(&row.name))
}

/// Whether one of `outside` is `path` or a folder holding it.
pub(super) fn declared(outside: &[PathBuf], path: &Path) -> bool {
    let canonical = path.canonicalize().ok();
    outside.iter().any(|entry| path.starts_with(entry) || canonical.as_ref().is_some_and(|c| c.starts_with(entry)))
}

/// `jin.toml`'s `outside` entries as absolute paths: `~/` from the home folder, a relative entry from `top`, `.`
/// and `..` resolved by name, and the real path as well when the entry exists.
pub(super) fn resolve(top: &Path, entries: &[String]) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let mut out = Vec::new();
    for entry in entries {
        let joined = match entry.strip_prefix("~/") {
            Some(rest) => home.join(rest),
            None => top.join(entry),
        };
        let mut path = PathBuf::new();
        for part in joined.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir => {
                    path.pop();
                }
                other => path.push(other.as_os_str()),
            }
        }
        if let Ok(real) = path.canonicalize() {
            out.push(real);
        }
        out.push(path);
    }
    out
}

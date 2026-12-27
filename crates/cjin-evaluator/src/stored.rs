use super::real_paths::RealPaths;
use cjin_rows::{pinned, Row, OUT, STAT, WT};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub(super) fn kept(row: &Row, outside: &[PathBuf], top: &Path, real: &RealPaths, tracked: &BTreeSet<String>) -> bool {
    let file = match row.kind.as_str() {
        OUT => PathBuf::from(&row.name),
        WT | STAT => top.join(&row.name),
        _ => return pinned(row, tracked),
    };
    !declared(outside, &file, real) && (pinned(row, tracked) || row.kind == OUT)
}

pub(super) fn declared(outside: &[PathBuf], path: &Path, real: &RealPaths) -> bool {
    if outside.is_empty() {
        return false;
    }
    outside.iter().any(|entry| path.starts_with(entry))
        || real.get(path).is_some_and(|c| outside.iter().any(|entry| c.starts_with(entry)))
}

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
        if let Some(real) = real_path(&path) {
            out.push(real);
        }
        out.push(path);
    }
    out
}

fn real_path(path: &Path) -> Option<PathBuf> {
    path.ancestors().find_map(|dir| {
        let real = dir.canonicalize().ok()?;
        let rest = path.strip_prefix(dir).ok()?;
        Some(if rest.as_os_str().is_empty() { real } else { real.join(rest) })
    })
}

#[cfg(test)]
#[path = "stored_tests.rs"]
mod stored_tests;

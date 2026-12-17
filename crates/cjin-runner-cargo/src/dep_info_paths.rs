//! Worktree paths named in a compiler's dependency file, without reading or hashing those files.
use cjin_rows::RowSource;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// The worktree-relative `/`-separated paths named in `dep_info` (`<artifact>.d`), skipping target and private files.
/// Used by `listing_only` (`cjin init`), which needs the compiled source set to place tests and detect test modules
/// without hashing every source file.
pub(super) fn dep_info_paths(dep_info: &Path, base: &Path, target_dir: &Path, evaluator: &dyn RowSource)
    -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(dep_info).map_err(|e| format!("{}: {e}", dep_info.display()))?;
    let mut paths = BTreeSet::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = normalize(&base.join(&dep));
            if path.starts_with(target_dir) || evaluator.private(&path) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(evaluator.top()) {
                paths.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(paths)
}

fn split_escaped(deps: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = deps.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => current.push(chars.next().unwrap_or(' ')),
            ' ' if !current.is_empty() => out.push(std::mem::take(&mut current)),
            ' ' => {}
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => { out.pop(); }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

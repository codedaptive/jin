//! Rows from a compiler's dependency file.

use super::{Evaluator, Row, WT};
use std::path::Path;

/// The worktree files a cargo dependency file (`<binary>.d`) names as compiled into its target, as `wt` rows with
/// their hashes now. Relative paths are rustc's, relative to the workspace root `base`. Files outside the worktree (registry sources) are left to the lock file's rows.
pub fn rows_from_dep_info(dep_info: &Path, base: &Path, evaluator: &Evaluator) -> Result<Vec<Row>, String> {
    let text = std::fs::read_to_string(dep_info).map_err(|e| format!("{}: {e}", dep_info.display()))?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = normalize(&base.join(&dep));
            if let Ok(rel) = path.strip_prefix(&evaluator.top) {
                rows.push(evaluator.now(WT, rel.to_string_lossy().replace('\\', "/")));
            }
        }
    }
    rows.sort();
    rows.dedup();
    Ok(rows)
}

/// The space-separated paths of a make rule, with `\ ` as an escaped space.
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

/// `path` with `.` and `..` resolved by name.
fn normalize(path: &Path) -> std::path::PathBuf {
    let mut out = std::path::PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

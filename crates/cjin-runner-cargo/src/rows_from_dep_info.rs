//! Rows from a compiler's dependency file.

use cjin_rows::RowSource;
use cjin_rows::{Row, WT};
use std::path::Path;

/// The worktree files a cargo dependency file (`<binary>.d`) names as compiled into its target, as `wt` rows with
/// their hashes now. Relative paths are rustc's, relative to the workspace root `base`. A file outside the worktree
/// is a row only when `jin.toml` declares it under `outside`: registry sources, the toolchain's and other
/// repositories' source never make a result stale. A declared file is a row even inside the target folder: a
/// declaration wins over every exclusion.
pub(super) fn rows_from_dep_info(dep_info: &Path, base: &Path, target_dir: &Path, evaluator: &dyn RowSource) -> Result<Vec<Row>, String> {
    let text = std::fs::read_to_string(dep_info).map_err(|e| format!("{}: {e}", dep_info.display()))?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = normalize(&base.join(&dep));
            let declared = evaluator.declared_outside(&path);
            if !declared && (path.starts_with(target_dir) || evaluator.private(&path)) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(evaluator.top()) {
                rows.push(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
            } else if declared && path.is_file() {
                rows.push(evaluator.now(cjin_rows::OUT, &path.to_string_lossy()));
            }
        }
    }
    rows.sort();
    rows.dedup();
    Ok(rows)
}

/// Whether `path` is pinned by something other than its own content: a registry or git dependency's source (the lock
/// file's rows) or the toolchain's (rustc's version row).
pub(super) fn pinned_elsewhere(path: &Path) -> bool {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let cargo = std::env::var_os("CARGO_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| home.join(".cargo"));
    let rustup = std::env::var_os("RUSTUP_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| home.join(".rustup"));
    [cargo.join("registry"), cargo.join("git"), rustup].iter().any(|dir| path.starts_with(dir))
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

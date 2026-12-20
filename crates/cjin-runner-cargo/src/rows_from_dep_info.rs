use cjin_rows::RowSource;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "rows_from_dep_info_tests.rs"]
mod tests;

pub(super) fn rows_from_dep_info(dep_info: &Path, base: &Path, target_dir: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>)
    -> Result<Option<Vec<Row>>, String> {
    let text = match std::fs::read_to_string(dep_info) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", dep_info.display())),
    };
    let top = evaluator.top();
    let common = common_dir(top);
    let mut rows = Vec::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = calling_path(normalize(&base.join(dep)), top, common.as_deref());
            rows.extend(dep_row(&path, target_dir, evaluator, tracked));
        }
    }
    rows.sort();
    rows.dedup();
    Ok(Some(rows))
}

fn common_dir(root: &Path) -> Option<PathBuf> {
    let git = root.join(".git");
    if git.is_dir() {
        return git.canonicalize().ok();
    }
    let marker = std::fs::read_to_string(git).ok()?;
    let admin = root.join(marker.trim_end().strip_prefix("gitdir: ")?);
    match std::fs::read_to_string(admin.join("commondir")) {
        Ok(dir) => admin.join(dir.trim_end()).canonicalize().ok(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => admin.canonicalize().ok(),
        Err(_) => None,
    }
}

fn calling_path(path: PathBuf, top: &Path, common: Option<&Path>) -> PathBuf {
    let Some(common) = common else { return path };
    if path.starts_with(top) {
        return path;
    }
    path.ancestors().skip(1)
        .find(|root| common_dir(root).as_deref() == Some(common))
        .and_then(|root| path.strip_prefix(root).ok())
        .map(|rest| top.join(rest))
        .unwrap_or(path)
}

fn dep_row(path: &Path, target: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> Option<Row> {
    let declared = evaluator.declared_outside(path);
    if !declared && (super::build_output::build_output(path, evaluator.top(), target, tracked) || evaluator.private(path)) {
        return None;
    }
    if let Ok(rel) = path.strip_prefix(evaluator.top()) {
        return Some(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
    }
    (declared && path.is_file()).then(|| evaluator.now(cjin_rows::OUT, &path.to_string_lossy()))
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

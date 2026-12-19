use cjin_rows::RowSource;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn rows_from_dep_info(dep_info: &Path, base: &Path, target_dir: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>)
    -> Result<Option<Vec<Row>>, String> {
    let text = match std::fs::read_to_string(dep_info) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", dep_info.display())),
    };
    let mut rows = Vec::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = normalize(&base.join(&dep));
            let real = super::snapshot::resolved(&path);
            let declared = evaluator.declared_outside(&path) || evaluator.declared_outside(&real);
            if !declared && (super::build_output::build_output(&path, evaluator.top(), target_dir, tracked) || evaluator.private(&path)) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(evaluator.top()) {
                rows.push(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
            } else if declared && (real.is_file() || !real.exists()) {
                rows.push(evaluator.now(cjin_rows::OUT, &real.to_string_lossy()));
            }
        }
    }
    rows.sort();
    rows.dedup();
    Ok(Some(rows))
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

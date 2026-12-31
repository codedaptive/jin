use crate::cargo_path;
use cjin_rows::RowSource;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn rows_from_dep_info(dep_info: &Path, base: &Path, target_dir: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>)
    -> Result<Option<Vec<Row>>, String> {
    let text = match std::fs::read_to_string(dep_info) {
        Ok(text) => text,
        Err(e) if read_regular::PathKind::from(&e) == read_regular::PathKind::Absent => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", dep_info.display())),
    };
    let top = cargo_path(evaluator.top(), plain_path::canonical)?;
    let target_dir = cargo_path(target_dir, plain_path::canonical)?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let Some((target, deps)) = line.split_once(": ") else { continue };
        if target.ends_with(".d") || target.trim().is_empty() {
            continue;
        }
        for dep in split_escaped(deps) {
            let path = cargo_path(&base.join(dep), plain_path::key)?;
            let declared = evaluator.declared_outside(&path);
            if !declared && (crate::build_output::build_output(&path, &top, &target_dir, tracked) || evaluator.private(&path)) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(&top) {
                rows.push(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
            } else if declared && path.is_file() {
                rows.push(evaluator.now(cjin_rows::OUT, &path.to_string_lossy()));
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

use super::Evaluator;
use cjin_rows::{settled, Row, OUT, STAT, WT};
use std::path::{Component, Path, PathBuf};

#[cfg(test)]
#[path = "stored_tests.rs"]
mod tests;

pub(super) fn kept(row: &Row, eval: &Evaluator) -> bool {
    match row.kind.as_str() {
        OUT => !declared(&eval.outside, Path::new(&row.name)),
        WT | STAT => settled(row) && eval.tracked.contains(&row.name)
            && !declared(&eval.outside, &eval.top.join(&row.name)),
        _ => settled(row),
    }
}

pub(super) fn declared(outside: &[PathBuf], path: &Path) -> bool {
    outside.iter().any(|entry| path.starts_with(entry))
        || !outside.is_empty() && path.canonicalize().is_ok_and(|real| outside.iter().any(|entry| real.starts_with(entry)))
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

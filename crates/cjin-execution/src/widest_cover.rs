use crate::Execution;
use cjin_rows::{written_name, Row, LIST, OUT, WT};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub fn widest_cover(ctx: &Execution<'_>) -> Vec<Row> {
    let mut dirs = BTreeSet::from([written_name("")]);
    let mut rows = Vec::new();
    for file in ctx.tracked {
        rows.push(ctx.evaluator.now(WT, file));
        dirs.extend(file.match_indices('/').map(|(end, _)| &file[..end]));
    }
    rows.extend(dirs.into_iter().map(|dir| ctx.evaluator.now(LIST, dir)));
    let mut seen = BTreeSet::new();
    for entry in &ctx.config.outside {
        let name = outside_name(ctx.evaluator.top(), entry);
        if seen.insert(name.clone()) {
            rows.push(ctx.evaluator.now(OUT, &name));
        }
    }
    for name in ctx.evaluator.outside_files() {
        if seen.insert(name.clone()) {
            rows.push(ctx.evaluator.now(OUT, &name));
        }
    }
    rows
}

fn outside_name(top: &Path, entry: &str) -> String {
    let joined = match entry.strip_prefix("~/") {
        Some(rest) => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(rest),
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
    path.canonicalize().unwrap_or(path).to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "widest_cover_tests.rs"]
mod tests;

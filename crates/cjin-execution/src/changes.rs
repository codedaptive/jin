use super::Execution;
use cjin_rows::{Row, LIST, OUT, STAT, WT};
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) const LOST: &str = "the worktree (a file event was lost)";

pub(super) fn edited(
    ctx: &Execution<'_>,
    inputs: &[Row],
    outputs: &BTreeSet<String>,
    run: &cjin_tracer::Traced,
    started: SystemTime,
) -> Option<String> {
    let (mut events, lost) = ctx.events.map(|since| since(started)).unwrap_or_default();
    if lost {
        return Some(LOST.into());
    }
    let mut parents: BTreeSet<_> = outputs.iter().map(|name| parent(name).to_owned()).collect();
    for path in run.created.iter().chain(&run.writes) {
        if let Ok(rel) = path.strip_prefix(ctx.evaluator.top()) {
            if let Some(dir) = cache_parent(&rel.to_string_lossy()) {
                parents.insert(dir.to_owned());
            }
        }
    }
    events.retain(|name| {
        if let Some(dir) = cache_parent(name) {
            parents.insert(dir.to_owned());
            return false;
        }
        true
    });
    let directory = |name: &str| parents.contains(name) && !ctx.tracked.contains(name)
        && ctx.evaluator.now(STAT, name).hash == cjin_rows::DIRECTORY;
    events.retain(|name| !outputs.contains(name) && !directory(name));
    inputs.iter().find_map(|row| {
        match row.kind.as_str() {
            OUT if ctx.evaluator.declared_outside(std::path::Path::new(&row.name)) => {}
            WT | STAT | LIST => {
                if events.contains(&row.name) || row.kind == LIST && events.iter().any(|event| parent(event) == row.name) {
                    return Some(row.name.clone());
                }
                if directory(&row.name) {
                    return None;
                }
            }
            _ => return None,
        }
        ctx.evaluator.changed_since(std::slice::from_ref(row), started).map(|_| row.name.clone())
    })
}

/// Match a whole path component so that similar package names still count.
fn cache_parent(name: &str) -> Option<&str> {
    let cache = std::path::Path::new(name).ancestors().find(|p| p.ends_with(cjin_tree::BYTECODE_CACHE))?;
    Some(parent(cache.to_str()?))
}

fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

pub(super) fn snapshot(ctx: &Execution<'_>, inputs: &[Row], edited: Option<&str>) -> Vec<Row> {
    let mut rows: Vec<_> = inputs.iter().map(|r| {
        if r.kind == LIST { r.clone() } else { ctx.evaluator.now(&r.kind, &r.name) }
    }).collect();
    if let Some(file) = edited.filter(|file| !rows.iter().any(|row| row.name == *file)) {
        rows.push(ctx.evaluator.now(WT, file));
    }
    rows.sort();
    rows.dedup();
    rows
}

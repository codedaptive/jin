//! Compare the inputs of a single run with timestamps and file events.
use super::Execution;
use cjin_rows::{Row, LIST, STAT, WT};
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) const LOST: &str = "the worktree (a file event was lost)";

/// Creating or removing a child also changes the containing directory's mtime.
/// Keep checking the other members of any listing, including edits undone during the test.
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
    // The cache itself has no row, but making it changes the package directory's timestamp.
    // A parallel worker may have made it, in which case only the watcher saw the creation.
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
    if let Some(file) = events.iter().find(|file| ctx.tracked.contains(*file)) {
        return Some(file.clone());
    }
    for row in inputs.iter().filter(|r| matches!(r.kind.as_str(), WT | STAT | LIST)) {
        if events.contains(&row.name) {
            return Some(row.name.clone());
        }
        if row.kind == LIST && events.iter().any(|event| parent(event) == row.name) {
            return Some(row.name.clone());
        }
        if !directory(&row.name) && ctx.evaluator.changed_since(std::slice::from_ref(row), started).is_some() {
            return Some(row.name.clone());
        }
    }
    None
}

/// Match a whole path component so that similar package names still count.
fn cache_parent(name: &str) -> Option<&str> {
    let cache = std::path::Path::new(name).ancestors().find(|p| p.ends_with(cjin_tree::BYTECODE_CACHE))?;
    Some(parent(cache.to_str()?))
}

fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

/// Remember what was present *after* the edit. The refused test's own edit
/// must not immediately qualify it for another attempt.
pub(super) fn snapshot(ctx: &Execution<'_>, inputs: &[Row], edited: Option<&str>) -> Vec<Row> {
    let mut rows: Vec<_> = inputs.iter().map(|r| {
        // Listings carry the names excluded by this specific trace.
        if r.kind == LIST { r.clone() } else { ctx.evaluator.now(&r.kind, &r.name) }
    }).collect();
    if let Some(file) = edited {
        rows.push(ctx.evaluator.now(WT, file));
    }
    rows.sort();
    rows.dedup();
    rows
}

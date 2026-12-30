use super::{lost_event, mark_failed, parent};
use crate::{cache_parent::cache_parent, directory::directory, settled_events::settled_events, Execution};
use cjin_rows::{Row, WatchedChanges, LIST, OUT, STAT, WT};
use cjin_runner::{MetFault, Unkept};
use read_regular::PathKind;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

pub(crate) fn edited(
    ctx: &Execution<'_>,
    inputs: &[Row],
    outputs: &BTreeSet<String>,
    run: &cjin_tracer::Traced,
    started: SystemTime,
    started_monotonic: Instant,
    rewrites: Option<&crate::Rewrites>,
) -> (Option<Unkept>, Option<MetFault>) {
    let mut changes = crate::legacy_reports::legacy_reports(ctx, started, started_monotonic).unwrap_or_default();
    let mark = mark_failed(&changes);
    let late = changes.late.then_some(Unkept::LateReports);
    let changed = lost_event(&changes)
        .or_else(|| changed_input(ctx, &mut changes, inputs, outputs, run, started, rewrites));
    (changed.or(late), mark)
}

fn changed_input(
    ctx: &Execution<'_>,
    changes: &mut WatchedChanges,
    inputs: &[Row],
    outputs: &BTreeSet<String>,
    run: &cjin_tracer::Traced,
    started: SystemTime,
    rewrites: Option<&crate::Rewrites>,
) -> Option<Unkept> {
    let own = |name: &str| {
        let rewrites = rewrites?;
        let record = rewrites.locks.get(name)?;
        crate::own_write_unchanged(record, (rewrites.stamp)(&ctx.evaluator.top().join(name)), &ctx.evaluator.now(WT, name).hash)
    };
    changes.written.retain(|name| own(name) != Some(true));
    changes.named.retain(|name| own(name).is_none());
    let canonical = |path: &Path| plain_path::canonical_or_named(path, |e| PathKind::from(e) == PathKind::Absent);
    let (top, _) = canonical(ctx.evaluator.top());
    let mut parents: BTreeSet<_> = outputs.iter().map(|name| parent(name).to_owned()).collect();
    let key = |path: &Path| plain_path::key_or_named(path, |e| PathKind::from(e) == PathKind::Absent);
    let writes = write_names(run, &top, &mut parents, canonical, key);
    settled_events(ctx, changes, outputs, &mut parents, started);
    let made = rewrites.filter(|r| !r.made.is_empty());
    let mut evidence = None;
    inputs.iter().find_map(|row| {
        match row.kind.as_str() {
            OUT if ctx.evaluator.declared_outside(std::path::Path::new(&row.name)) => {}
            WT | STAT if cjin_rows::settled(row) && ctx.tracked.contains(&row.name)
                && !ctx.evaluator.declared_outside(&ctx.evaluator.top().join(&row.name)) => {
                return None;
            }
            WT | STAT | LIST => {
                if row.kind != LIST {
                    if let Some(same) = own(&row.name) {
                        return (!same).then(|| row.name.clone());
                    }
                }
                if row.kind == WT && made.is_some_and(|r| {
                    unchanged_rewrite(r, &top, &row.name, &writes, started, || ctx.evaluator.now(WT, &row.name).hash)
                }) {
                    return None;
                }
                if crate::named_by_events::named_by_events(row, changes) {
                    return Some(row.name.clone());
                }
                if directory(ctx, &parents, &row.name) {
                    return None;
                }
            }
            _ => return None,
        }
        let evidence = evidence.get_or_insert_with(|| crate::evidence_from_trace(run));
        ctx.evaluator.changed_since(std::slice::from_ref(row), started, Some(evidence)).map(|_| row.name.clone())
    }).map(Unkept::Changed)
}

#[derive(Default)]
struct WriteNames {
    paths: BTreeSet<PathBuf>,
    keyed: BTreeSet<PathBuf>,
    unresolved: bool,
}

fn write_names(
    run: &cjin_tracer::Traced, top: &Path, parents: &mut BTreeSet<String>, canonical: impl Fn(&Path) -> (PathBuf, bool),
    key: impl Fn(&Path) -> (PathBuf, bool),
) -> WriteNames {
    let partial: BTreeSet<_> = run.processes.values()
        .flat_map(|process| process.writes.intersection(&process.unresolved))
        .chain(&run.unresolved).map(|path| path.as_path()).collect();
    let named = |path: &Path, resolve: &dyn Fn(&Path) -> (PathBuf, bool)| {
        if partial.contains(path) { (path.to_owned(), true) } else { resolve(path) }
    };
    let mut writes = WriteNames::default();
    let mut record = |path: &Path, (name, unresolved): (PathBuf, bool)| {
        let (keyed, unkeyed) = named(path, &key);
        writes.unresolved |= unresolved || unkeyed;
        writes.paths.insert(name);
        writes.keyed.insert(keyed);
    };
    for path in run.created.union(&run.writes) {
        let write = named(path, &canonical);
        if let Ok(rel) = write.0.strip_prefix(top) {
            if let Some(dir) = cache_parent(&rel.to_string_lossy()) {
                parents.insert(dir.to_owned());
            }
        }
        if run.writes.contains(path) {
            record(path, write);
        }
    }
    for process in run.processes.values() {
        for path in process.writes.difference(&run.writes) {
            record(path, named(path, &canonical));
        }
    }
    writes
}

fn unchanged_rewrite(
    rewrites: &crate::Rewrites, top: &Path, name: &str, writes: &WriteNames, started: SystemTime,
    now: impl FnOnce() -> String,
) -> bool {
    if writes.unresolved {
        return false;
    }
    let key = top.join(name);
    let Some(record) = rewrites.made.get(&key) else { return false };
    if (rewrites.stamp)(&key).as_ref() != Some(record) || rewrites.modes.get(name) != Some(&record.mode) {
        return false;
    }
    let written = writes.keyed.contains(&key) || writes.paths.contains(&key);
    crate::same_bytes(rewrites.before.recorded(name, started), &now(), written)
}

#[cfg(test)]
#[path = "edited_tests.rs"]
mod tests;

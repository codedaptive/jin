use super::{cache_parent::cache_parent, directory::directory, settled_events::settled_events};
use super::Execution;
use cjin_rows::{Row, LIST, OUT, STAT, WT};
use read_regular::PathKind;
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) const LOST: &str = "the worktree (a file event was lost)";

pub(super) fn edited(
    ctx: &Execution<'_>,
    inputs: &[Row],
    outputs: &BTreeSet<String>,
    run: &cjin_tracer::Traced,
    started: SystemTime,
    rewrites: Option<&crate::Rewrites>,
) -> Option<String> {
    let mut changes = ctx.events.map(|since| since(started)).unwrap_or_default();
    if changes.lost {
        return Some(LOST.into());
    }
    let own = |name: &str| {
        let rewrites = rewrites?;
        let record = rewrites.locks.get(name)?;
        crate::own_write_unchanged(record, (rewrites.stamp)(&ctx.evaluator.top().join(name)), &ctx.evaluator.now(WT, name).hash)
    };
    changes.written.retain(|name| own(name) != Some(true));
    changes.named.retain(|name| own(name).is_none());
    let mut parents: BTreeSet<_> = outputs.iter().map(|name| parent(name).to_owned()).collect();
    for path in run.created.iter().chain(&run.writes) {
        if let Ok(rel) = path.strip_prefix(ctx.evaluator.top()) {
            if let Some(dir) = cache_parent(&rel.to_string_lossy()) {
                parents.insert(dir.to_owned());
            }
        }
    }
    settled_events(ctx, &mut changes, outputs, &mut parents, started);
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
                if row.kind == WT {
                    match unchanged_rewrite(ctx, rewrites, row, run, started) {
                        Ok(true) => return None,
                        Ok(false) => {}
                        Err(_) => return Some(row.name.clone()),
                    }
                }
                if super::named_by_events::named_by_events(row, &changes) {
                    return Some(row.name.clone());
                }
                if directory(ctx, &parents, &row.name) {
                    return None;
                }
            }
            _ => return None,
        }
        ctx.evaluator.changed_since(std::slice::from_ref(row), started).map(|_| row.name.clone())
    })
}

fn unchanged_rewrite(
    ctx: &Execution<'_>, rewrites: Option<&crate::Rewrites>, row: &Row, run: &cjin_tracer::Traced, started: SystemTime,
) -> std::io::Result<bool> {
    let Some(rewrites) = rewrites.filter(|rewrites| !rewrites.made.is_empty()) else { return Ok(false) };
    let absent = |e: &std::io::Error| PathKind::from(e) == PathKind::Absent;
    let path = ctx.evaluator.top().join(&row.name);
    let real = match plain_path::canonical(&path, absent) {
        Ok(real) => real,
        Err(_) if row.hash.starts_with(cjin_rows::UNREADABLE) => return Ok(false),
        Err(error) => return Err(error),
    };
    let Some((found, record)) = rewrites.made.get_key_value(&path).or_else(|| rewrites.made.get_key_value(&real))
    else {
        return Ok(false);
    };
    let Some(current) = (rewrites.stamp)(found.as_path()).filter(|current| current == record) else { return Ok(false) };
    if rewrites.modes.get(&row.name) != Some(&current.mode) {
        return Ok(false);
    }
    let mut others = false;
    for write in run.processes.values().flat_map(|process| &process.writes).chain(&run.writes) {
        if *write == path || plain_path::canonical(write, absent)? == real {
            others = true;
            break;
        }
    }
    Ok(crate::same_bytes(rewrites.before.recorded(&row.name, started), &ctx.evaluator.now(WT, &row.name).hash, others))
}

pub(super) fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

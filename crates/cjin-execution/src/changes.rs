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
    rewrites: Option<&crate::Rewrites>,
) -> Option<String> {
    let (mut events, lost) = ctx.events.map(|since| since(started)).unwrap_or_default();
    if lost {
        return Some(LOST.into());
    }
    let own = |name: &str| {
        let rewrites = rewrites?;
        let record = rewrites.locks.get(name)?;
        let mode = (rewrites.stamp)(&ctx.evaluator.top().join(name)).map(|written| written.mode);
        crate::own_write_unchanged(record, started, &ctx.evaluator.now(WT, name).hash, mode)
    };
    events.retain(|name| own(name) != Some(true));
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
    events.retain(|name| super::counts::counts(super::read_stat::read_stat(&ctx.evaluator.top().join(name)), started));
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
                if row.kind == WT && unchanged_rewrite(ctx, rewrites, row, run, started) {
                    return None;
                }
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

fn unchanged_rewrite(
    ctx: &Execution<'_>, rewrites: Option<&crate::Rewrites>, row: &Row, run: &cjin_tracer::Traced, started: SystemTime,
) -> bool {
    let Some(rewrites) = rewrites.filter(|rewrites| !rewrites.made.is_empty()) else { return false };
    let path = ctx.evaluator.top().join(&row.name);
    let real = cjin_runner::resolved(&path);
    let Some((found, record)) = rewrites.made.get_key_value(&path).or_else(|| rewrites.made.get_key_value(&real))
    else {
        return false;
    };
    let Some(current) = (rewrites.stamp)(found.as_path()).filter(|current| current == record) else { return false };
    if rewrites.modes.get(&row.name) != Some(&current.mode) {
        return false;
    }
    let others = run.processes.values().flat_map(|process| &process.writes).chain(&run.writes)
        .any(|write| *write == path || cjin_runner::resolved(write) == real);
    crate::same_bytes(rewrites.before.recorded(&row.name, started), &ctx.evaluator.now(WT, &row.name).hash, others)
}

fn cache_parent(name: &str) -> Option<&str> {
    let cache = std::path::Path::new(name).ancestors().find(|p| p.ends_with(cjin_tree::BYTECODE_CACHE))?;
    Some(parent(cache.to_str()?))
}

fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

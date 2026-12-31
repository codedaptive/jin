use super::{cache_parent::cache_parent, counts::counts, directory::directory, read_stat::read_stat, Execution};
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(crate) fn settled_events(
    ctx: &Execution<'_>,
    changes: &mut cjin_rows::WatchedChanges,
    outputs: &BTreeSet<String>,
    parents: &mut BTreeSet<String>,
    started: SystemTime,
) {
    changes.written.retain(|name| {
        if let Some(dir) = cache_parent(name) {
            parents.insert(dir.to_owned());
            return false;
        }
        true
    });
    changes.written.retain(|name| !outputs.contains(name) && !directory(ctx, parents, name));
    let recent = |name: &String| counts(read_stat(&ctx.evaluator.top().join(name)), started);
    changes.written.retain(recent);
    changes.named.retain(|name| cache_parent(name).is_none() && !outputs.contains(name) && recent(name));
}

#[cfg(test)]
#[path = "settled_events_tests.rs"]
mod tests;

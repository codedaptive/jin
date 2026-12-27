use super::{cache_parent::cache_parent, counts::counts, directory::directory, read_stat::read_stat, Execution};
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(crate) fn settled_events(
    ctx: &Execution<'_>,
    events: &mut BTreeSet<String>,
    outputs: &BTreeSet<String>,
    parents: &mut BTreeSet<String>,
    started: SystemTime,
) {
    events.retain(|name| {
        if let Some(dir) = cache_parent(name) {
            parents.insert(dir.to_owned());
            return false;
        }
        true
    });
    events.retain(|name| !outputs.contains(name) && !directory(ctx, parents, name));
    events.retain(|name| counts(read_stat(&ctx.evaluator.top().join(name)), started));
}

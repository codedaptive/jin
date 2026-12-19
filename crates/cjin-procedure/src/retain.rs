use crate::kept::Kept;
use crate::World;
use cjin_report::Report;
use cjin_store::{Holder, Live, Prune};
use std::collections::BTreeSet;

pub(crate) fn retain(world: &World, report: &Report, kept: &Kept) {
    if let Some(id) = world.call {
        world.store.close_call(id, Some(&holder(world, report, kept))).ok();
    }
    if kept.written.is_empty() && !report.ran.iter().any(|run| !run.result_id.is_empty()) {
        return;
    }
    let live = match world.repo.live_set(world.top) {
        Ok(Some(set)) => Some(Live {
            folders: set.folders.into_iter().collect(),
            commits: set.commits.into_iter().collect(),
        }),
        _ => None,
    };
    world.store.prune(&Prune { versions: Vec::new(), live }).ok();
}

fn holder(world: &World, report: &Report, kept: &Kept) -> Holder {
    let mut seen = BTreeSet::new();
    let results = report.answered.iter()
        .map(|(_, answer)| &answer.result_id)
        .chain(report.ran.iter().map(|run| &run.result_id))
        .filter(|id| !id.is_empty() && seen.insert(*id))
        .cloned()
        .collect();
    Holder {
        folder: world.top.to_path_buf(),
        commit: world.repo.head(world.top).ok().flatten().unwrap_or_default(),
        results,
        receipts: kept.held.union(&kept.written).filter(|id| !id.is_empty()).cloned().collect(),
    }
}

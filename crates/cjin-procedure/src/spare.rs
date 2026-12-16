//! Ruling 39 under ruling 43: which tests reached only through uncertain edges are left alone.
use crate::answer_of;
use crate::stored::Stored;
use crate::World;
use cjin_rows::{LIST, STAT, WT};
use std::collections::BTreeSet;

/// Drops from what `stored` would run the tests of `doubtful` (tests whose files Ting reaches only through uncertain
/// edges) that an earlier run saw read files and whose newest stored result is a pass (ruling 39), and returns their
/// ids. Their stored results were judged first (ruling 43): a doubtful test a stored failure, error or dispute answers
/// stays answered, one a refusal holds stays held, and one with no recorded reads, or whose newest result is not a
/// pass, runs.
pub(crate) fn spare(world: &World, stored: &mut Stored, doubtful: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let ids: Vec<String> = stored.to_run.iter().map(|(case, _)| case.id.clone()).filter(|id| doubtful.contains(id)).collect();
    if ids.is_empty() {
        return Ok(BTreeSet::new());
    }
    let regs = world.store.registrations_of(&ids)?;
    let groups = cjin_store::groups_for(world.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let observations = world.store.observations_of(&ids)?;
    let spared: BTreeSet<String> = ids.into_iter().filter(|test| {
        let read = regs.by_test.get(test).into_iter().flatten()
            .any(|(_, rows)| cjin_diff::expand_groups(rows, &groups).iter().any(|r| matches!(r.kind.as_str(), WT | STAT | LIST)));
        let newest = regs.latest_key.get(test).and_then(|key| observations.get(&(test.clone(), key.clone())));
        let passed = newest.and_then(|found| answer_of(&found.iter().collect::<Vec<_>>())).is_some_and(|answer| answer.outcome == "pass");
        read && passed
    }).collect();
    let runs: Vec<_> = stored.to_run.drain(..).zip(stored.estimates.drain(..)).collect();
    for ((case, why), estimate) in runs {
        if spared.contains(&case.id) {
            stored.claims.remove(&case.id);
        } else {
            stored.to_run.push((case, why));
            stored.estimates.push(estimate);
        }
    }
    Ok(spared)
}

//! Ruling 39 under ruling 43: which tests reached only through uncertain edges are left alone.
use crate::answer_of;
use crate::cases::id_path;
use crate::scope::{within, Scope};
use crate::select::Selection;
use crate::stored::Stored;
use crate::write::file_of;
use crate::World;
use cjin_cases::TestCase;
use cjin_rows::{LIST, STAT, WT};
use std::collections::BTreeSet;

/// Drops from what `stored` would run the tests of `doubtful` (tests whose files Ting reaches only through uncertain
/// edges) that an earlier run saw read files and whose newest stored result is a pass (ruling 39), and returns their
/// ids. Their stored results were judged first (ruling 43): a doubtful test a stored failure, error or dispute answers
/// stays answered, one a refusal holds stays held, and one with no recorded reads, or whose newest result is not a
/// pass, runs.
pub(crate) fn spare(world: &World, stored: &mut Stored, doubtful: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let ids: Vec<String> = stored.to_run.iter().map(|(case, _)| case.id.clone()).filter(|id| doubtful.contains(id)).collect();
    let spared = spareable(world, &ids)?;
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

/// The tests of `ids` ruling 39 leaves alone: an earlier run saw each read files, and its newest stored result is a
/// pass.
fn spareable(world: &World, ids: &[String]) -> Result<BTreeSet<String>, String> {
    if ids.is_empty() {
        return Ok(BTreeSet::new());
    }
    let regs = world.store.registrations_of(ids)?;
    let groups = cjin_store::groups_for(world.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
    let observations = world.store.observations_of(ids)?;
    Ok(ids.iter().filter(|test| {
        let read = regs.by_test.get(*test).into_iter().flatten()
            .any(|(_, rows)| cjin_diff::expand_groups(rows, &groups).iter().any(|r| matches!(r.kind.as_str(), WT | STAT | LIST)));
        let newest = regs.latest_key.get(*test).and_then(|key| observations.get(&((*test).clone(), key.clone())));
        let passed = newest.and_then(|found| answer_of(&found.iter().collect::<Vec<_>>())).is_some_and(|answer| answer.outcome == "pass");
        read && passed
    }).cloned().collect())
}

/// Before anything is listed or built, drops from `picked` (node `id`) each file Ting reaches only through uncertain
/// edges whose every test, as the current stored listings of every source the run would list it from name them, ruling 39 leaves alone and none
/// of which has a stored failure, error or dispute (`unsettled`); `findings` says so per file whose tests are not
/// picked otherwise. Such a file is not itself new or changed (that picks it whole), so the tests a listing named in
/// it are its tests. A file no stored listing names a test of stays, to be listed and judged by its tests' stored
/// results, and so does one whose listings are not current.
pub(crate) fn spare_unlisted(world: &World, scope: &Scope, id: &str, picked: &mut Selection, unsettled: &BTreeSet<String>,
    findings: &mut Vec<String>) -> Result<(), String> {
    let files: Vec<String> = picked.uncertain.keys().cloned().collect();
    let asked = picked.clone();
    for file in files {
        let known = listed_tests(world, scope, id, &file, &asked)?.unwrap_or_default();
        if known.is_empty() || known.iter().any(|test| unsettled.contains(test)) {
            continue;
        }
        let ids: Vec<String> = known.into_iter().collect();
        if spareable(world, &ids)?.len() == ids.len() {
            picked.uncertain.remove(&file);
            if ids.iter().any(|test| picked.ids.contains_key(test)) {
                continue;
            }
            findings.push(format!(
                "{file}: reached only through uncertain edges; each of its {} tests an earlier listing named was seen to read \
                 files and last passed, so it is left alone before anything is listed or built.", ids.len()
            ));
        }
    }
    Ok(())
}

/// The tests the current stored listings name in `file`. Every runner whose roots hold the file must have a current
/// stored listing of it, from its root, a path of node `id` inside the root or a source the run would list with
/// `picked` (`cases::targets`), so one runner's listing never stands for another's: a listing counts only while every
/// input it recorded is unchanged, so a test added since is never missed. None when no runner's root holds the file
/// or one runner has no current stored listing of it.
pub(crate) fn listed_tests(world: &World, scope: &Scope, id: &str, file: &str, picked: &Selection) -> Result<Option<BTreeSet<String>>, String> {
    let mut known = BTreeSet::new();
    let mut runners = 0;
    for runner in &world.config.runners {
        let roots: Vec<&String> = runner.roots.iter().map(|root| &root.path).filter(|root| within(std::slice::from_ref(*root), file)).collect();
        if roots.is_empty() {
            continue;
        }
        runners += 1;
        let mut sources: BTreeSet<String> = roots.iter().map(|root| (*root).clone()).collect();
        sources.extend(scope.node(id).paths.iter().filter(|p| within(std::slice::from_ref(*p), file)).cloned());
        sources.extend(roots.iter().flat_map(|root| crate::cases::targets(scope, id, runner, root, picked))
            .filter(|source| within(std::slice::from_ref(source), file)));
        let mut current = false;
        for source in sources {
            let now = |row: &cjin_rows::Row| world.rows.current(row);
            let Some(inventory) = cjin_discovery::matching_inventory(world.store, &format!("{}:{source}", runner.name), &now)? else {
                continue;
            };
            current = true;
            for test in inventory.tests {
                let Some(case) = TestCase::parse(&test, runner) else { continue };
                if within(&[id_path(&case)], file) && file_of(world, &test)?.as_deref() == Some(file) {
                    known.insert(test);
                }
            }
        }
        if !current {
            return Ok(None);
        }
    }
    Ok((runners > 0).then_some(known))
}

use crate::answer_of;
use crate::cases::id_path;
use crate::scope::{within, Scope};
use crate::select::Selection;
use crate::stored::Stored;
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use cjin_rows::{LIST, STAT, WT};
use cjin_report::Answer;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn spare(world: &World, stored: &mut Stored, doubtful: &BTreeSet<String>, changed: &[String]) -> Result<(), String> {
    let ids: Vec<String> = stored.to_run.iter().map(|(case, _)| case.id.clone()).filter(|id| doubtful.contains(id)).collect();
    let mut spared = world.spareable(&ids, changed)?;
    let runs: Vec<_> = stored.to_run.drain(..).zip(stored.estimates.drain(..)).collect();
    for ((case, why), estimate) in runs {
        if let Some(answer) = spared.remove(&case.id) {
            stored.claims.remove(&case.id);
            stored.spared.push((case, answer));
        } else {
            stored.to_run.push((case, why));
            stored.estimates.push(estimate);
        }
    }
    Ok(())
}

impl World<'_> {
    pub(crate) fn spareable(&self, ids: &[String], changed: &[String]) -> Result<BTreeMap<String, Answer>, String> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let regs = self.store.registrations_of(ids)?;
        let groups = cjin_store::groups_for(self.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
        let observations = self.store.observations_of(ids)?;
        Ok(ids.iter().filter_map(|test| {
            let read = regs.by_test.get(test).into_iter().flatten()
                .any(|(_, rows)| cjin_diff::observed(rows, &groups).iter().any(|r| matches!(r.kind.as_str(), WT | STAT | LIST)));
            let newest_rows = regs.latest_key.get(test).and_then(|key| regs.by_test.get(test)?.get(key));
            let built = newest_rows.is_some_and(|rows| cjin_diff::built(rows, &groups).iter().any(|r| changed.contains(&r.name)));
            let newest = regs.latest_key.get(test).and_then(|key| observations.get(&(test.clone(), key.clone())));
            let passed = newest.and_then(|found| answer_of(&found.iter().collect::<Vec<_>>())).filter(|answer| answer.outcome == "pass")?;
            (read && !built).then(|| (test.clone(), passed))
        }).collect())
    }
}

pub(crate) fn spare_unlisted(world: &World, scope: &Scope, id: &str, picked: &mut Selection, unsettled: &BTreeSet<String>, ignored: bool,
    changed: &[String], findings: &mut Vec<String>) -> Result<Vec<(TestCase, Answer)>, String> {
    let mut left = Vec::new();
    let files: Vec<String> = picked.uncertain.keys().cloned().collect();
    let asked = picked.clone();
    for file in files {
        let known = listed_tests(world, scope, id, &file, &asked, ignored)?.unwrap_or_default();
        if known.is_empty() || known.iter().any(|test| unsettled.contains(test)) {
            continue;
        }
        let ids: Vec<String> = known.into_iter().collect();
        let spared = world.spareable(&ids, changed)?;
        if spared.len() == ids.len() {
            picked.uncertain.remove(&file);
            if ids.iter().any(|test| picked.ids.contains_key(test)) {
                continue;
            }
            left.extend(spared.into_iter().filter_map(|(test, answer)| {
                world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)).map(|case| (case, answer))
            }));
            findings.push(format!(
                "{file}: reached only through uncertain edges; each of its {} tests an earlier listing named was seen to read \
                 files and last passed, so it is left alone before anything is listed or built.", ids.len()
            ));
        }
    }
    Ok(left)
}

pub(crate) fn listed_tests(world: &World, scope: &Scope, id: &str, file: &str, picked: &Selection, ignored: bool) -> Result<Option<BTreeSet<String>>, String> {
    let mut known = BTreeSet::new();
    let mut runners = 0;
    for runner in &world.config.runners {
        let roots: Vec<&String> = runner.roots.iter().map(|root| &root.path).filter(|root| within(std::slice::from_ref(*root), file)).collect();
        if roots.is_empty() {
            continue;
        }
        runners += 1;
        let mut sources = BTreeSet::new();
        for root in roots {
            let holding: Vec<String> = crate::cases::targets(scope, id, runner, root, picked).into_iter()
                .filter(|source| within(std::slice::from_ref(source), file)).collect();
            if holding.is_empty() {
                sources.insert(root.clone());
            }
            sources.extend(holding);
        }
        for source in sources {
            let now = |row: &cjin_rows::Row| world.rows.current(row);
            let Some(inventory) = cjin_discovery::matching_inventory(world.store, &format!("{}:{source}", runner.name), &now)? else {
                return Ok(None);
            };
            for test in inventory.tests.into_iter().chain(inventory.ignored.into_iter().filter(|_| ignored)) {
                let Some(case) = TestCase::parse(&test, runner) else { continue };
                let path = id_path(&case);
                if within(&[path.trim_end_matches('/').to_string()], file) && owner_file(world, scope, &test)?.as_deref() == Some(file) {
                    known.insert(test);
                }
            }
        }
    }
    Ok((runners > 0).then_some(known))
}

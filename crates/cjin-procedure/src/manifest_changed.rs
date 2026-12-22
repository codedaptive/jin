use crate::has_stored_result::has_stored_result;
use crate::manifest_folder::manifest_folder;
use crate::manifest_reason::manifest_reason;
use crate::scope::Changed;
use crate::World;
use cjin_cases::{path_within, RunnerConfig, TestCase};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn manifest_changed(
    world: &World,
    changed: &Changed,
    found: &[(String, String)],
) -> Result<Vec<(String, String)>, String> {
    let files: Vec<(String, String)> = changed.files.iter()
        .filter_map(|file| manifest_folder(file).map(|folder| (file.clone(), folder)))
        .collect();
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let already_found: BTreeSet<&str> = found.iter().map(|(test, _)| test.as_str()).collect();
    let mut asked = BTreeMap::new();
    let mut emitted = BTreeSet::new();
    let mut sources = BTreeMap::new();
    let mut picked = Vec::new();
    for (file, folder) in files {
        for runner in world.config.runners.iter().filter(|runner| runner.kind == "cargo") {
            for root in &runner.roots {
                if folder != "." && !path_within(&folder, &root.path) {
                    continue;
                }
                let source = format!("{}:{}", runner.name, root.path);
                if !sources.contains_key(&source) {
                    let loaded = stored_cases(world, runner, &source, &already_found)?;
                    sources.insert(source.clone(), loaded);
                }
                for (test, case) in &sources[&source] {
                    let key = (case.id.clone(), file.clone());
                    let builds = *asked.entry(key).or_insert_with(|| world.runners.runner(&runner.kind).builds_from(case, &file));
                    if !emitted.insert((test.clone(), file.clone())) {
                        continue;
                    }
                    let Some(reason) = manifest_reason(builds, &file) else {
                        continue;
                    };
                    picked.push((test.clone(), reason));
                }
            }
        }
    }
    Ok(picked)
}

fn stored_cases(
    world: &World,
    runner: &RunnerConfig,
    source: &str,
    already_found: &BTreeSet<&str>,
) -> Result<Vec<(String, TestCase)>, String> {
    let tests: Vec<String> = match cjin_discovery::matching_inventory(world.store, source, &|row| world.rows.current(row)).map_err(|e| format!("4:{e}"))? {
        Some(inventory) => inventory.tests,
        None => world.store.inventories_of(source).map_err(|e| format!("4:{e}"))?
            .into_iter().flat_map(|inventory| inventory.tests).collect(),
    };
    let cases: Vec<(String, TestCase)> = tests.into_iter()
        .filter(|test| !already_found.contains(test.as_str()))
        .filter_map(|test| TestCase::parse(&test, runner).map(|case| (test, case)))
        .collect();
    let ids: Vec<String> = cases.iter().map(|(_, case)| case.id.clone()).collect();
    let regs = world.store.registrations_of(&ids).map_err(|e| format!("4:{e}"))?;
    Ok(cases.into_iter().filter(|(_, case)| has_stored_result(&regs, &case.id)).collect())
}

use crate::failure::Failure;
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::stored_owners::stored_owners;
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unsettled(world: &World, scope: &Scope) -> Result<BTreeSet<String>, String> {
    let found = crate::unsettled_among::unsettled_among(world, &prefixes(world, scope))?;
    Ok(found.into_iter().filter(|test| {
        world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| scope.may_hold(&case))
    }).collect())
}

/// How the id of a test a node in `scope` may hold starts. For each path of each zone in scope, and, with the
/// repository node in scope, each test file declaring a level above the zones: a test of a file or package inside it,
/// and for a cargo runner a test of a package whose folder holds it (`<package>/<kind>/`), the top-level package
/// (`/<kind>/`) included. Every test of a runner only when the repository node holds the lowest level (no zone).
pub(crate) fn prefixes(world: &World, scope: &Scope) -> Vec<String> {
    let lowest = world.config.levels.first();
    let everything = scope.root && lowest.is_some_and(|l| scope.repo_levels.contains(l));
    let mut paths: Vec<&String> = scope.zones.iter().flat_map(|zone| scope.node(zone).paths.iter()).collect();
    if scope.root {
        paths.extend(scope.declared.iter().filter(|(_, level)| scope.repo_levels.contains(level)).map(|(file, _)| file));
    }
    prefixes_of(world, &paths, everything)
}

/// How the id of a test written under one of `paths` starts, as `prefixes` says; every test of a runner with
/// `everything`.
pub(crate) fn prefixes_of(world: &World, paths: &[&String], everything: bool) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    for runner in &world.config.runners {
        if everything {
            out.insert(format!("{}:", runner.name));
            continue;
        }
        for path in paths {
            out.insert(format!("{}:{path}/", runner.name));
            out.insert(format!("{}:{path}::", runner.name));
            if runner.kind == "cargo" {
                let mut folder = Some(path.as_str());
                while let Some(at) = folder {
                    for kind in ["unit", "bin", "test", "doc"] {
                        out.insert(format!("{}:{at}/{kind}/", runner.name));
                    }
                    folder = Some(at.rsplit_once('/').map_or("", |(up, _)| up)).filter(|_| !at.is_empty());
                }
            }
        }
    }
    out.into_iter().collect()
}

pub(crate) const STORED: &str = "a stored ";

pub(crate) fn failing(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, unsettled: &BTreeSet<String>)
    -> Result<Vec<(String, Failure)>, String> {
    let mut owned = Vec::new();
    for test in unsettled {
        let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) else { continue };
        if !scope.near(id, &case) {
            continue;
        }
        let Some(file) = owner_file(world, test)? else { continue };
        owned.push((case, file));
    }
    let folders: Vec<String> = owned.iter().filter(|(_, file)| file.ends_with('/')).map(|(case, _)| case.id.clone()).collect();
    let stored_files = stored_owners(world.store, &folders)?;
    let held = if owned.is_empty() { None } else { receipt_tests(world, scope, id, level)? };
    let mut picked = Vec::new();
    let mut files = BTreeMap::new();
    for (case, file) in owned {
        let file = stored_files.get(&case.id).cloned().unwrap_or(file);
        if claims(scope, id, level, held.as_ref(), &case.id, &file) {
            files.insert(case.id.clone(), file);
            picked.push((case, Vec::new()));
        }
    }
    if picked.is_empty() {
        return Ok(Vec::new());
    }
    let judged = stored(world, scope, id, level, changed, picked, &files, false)?;
    let mut failed: Vec<_> = judged.answered.into_iter().filter(|(_, answer)| answer.outcome != "pass")
        .map(|(case, answer)| (case.id, Failure { outcome: answer.outcome, holds: true })).collect();
    failed.extend(judged.not_shown.into_iter().chain(judged.other_build).map(|(test, outcome)| (test, Failure { outcome, holds: false })));
    Ok(failed)
}

fn claims(scope: &Scope, id: &str, level: &str, held: Option<&BTreeSet<String>>, test: &str, file: &str) -> bool {
    held.is_some_and(|tests| tests.contains(test)) || scope.owns(id, level, file) || scope.owns_product(id, level, file)
}

fn receipt_tests(world: &World, scope: &Scope, id: &str, level: &str) -> Result<Option<BTreeSet<String>>, String> {
    let receipt = world.store.receipt_for(id, level, &scope.code(id).0).map_err(|e| format!("4:{e}"))?;
    Ok(receipt.map(|r| r.tests.into_iter().map(|t| t.test).collect()))
}

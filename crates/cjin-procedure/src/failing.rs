//! Ruling 43 before anything is trusted or selected: a stored failure, error or dispute for the code now.
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

/// The tests holding a stored result that is not a pass that may belong to a node in `scope`, told from their ids
/// alone before anything is listed. The store is asked only for the ids that start as a test of the scope's nodes can
/// (`prefixes`), so no other test's result is read; what it gives is then held to the scope exactly.
pub(crate) fn unsettled(world: &World, scope: &Scope) -> Result<BTreeSet<String>, String> {
    let found = world.store.unsettled_among(&prefixes(world, scope)).map_err(|e| format!("4:{e}"))?;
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

/// How the reason a test was picked for its stored failure, error or dispute starts.
pub(crate) const STORED: &str = "a stored ";

/// The tests of node `id` at `level`, among `unsettled` (the tests holding a stored result that is not a pass), whose
/// stored results answer for the code now with a failure, an error or a dispute, each with that outcome, judged as
/// `stored` judges a picked test. A test a partial receipt left out counts as much as one it holds. An id whose path
/// lies outside the node is passed over before its file is asked for.
pub(crate) fn failing(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, unsettled: &BTreeSet<String>)
    -> Result<Vec<(String, String)>, String> {
    let mut picked = Vec::new();
    let mut files = BTreeMap::new();
    for test in unsettled {
        let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) else { continue };
        if !scope.near(id, &case) {
            continue;
        }
        let Some(file) = owner_file(world, scope, test)? else { continue };
        if scope.owns(id, level, &file) || scope.owns_product(id, level, &file) {
            files.insert(test.clone(), file);
            picked.push((case, Vec::new()));
        }
    }
    if picked.is_empty() {
        return Ok(Vec::new());
    }
    let judged = stored(world, scope, id, level, changed, picked, &files, false)?;
    Ok(judged.answered.into_iter().filter(|(_, answer)| answer.outcome != "pass").map(|(case, answer)| (case.id, answer.outcome)).collect())
}

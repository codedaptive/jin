use crate::failure::Failure;
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::unread::Unread;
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
    -> Result<(Vec<(String, Failure)>, Vec<Unread>), cjin_runner::RunFault> {
    let mut picked = Vec::new();
    let mut files = BTreeMap::new();
    for test in unsettled {
        let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) else { continue };
        if !scope.near(id, &case) {
            continue;
        }
        if let Some(file) = picked_file(world, scope, id, level, test)? {
            files.insert(test.clone(), file);
            picked.push((case, Vec::new()));
        }
    }
    if picked.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let judged = stored(world, scope, id, level, changed, picked, &files)?;
    let mut failed: Vec<_> = judged.answered.into_iter().filter(|(_, answer)| answer.outcome != "pass")
        .map(|(case, answer)| (case.id, Failure { outcome: answer.outcome, holds: true })).collect();
    failed.extend(judged.not_shown.into_iter().map(|(test, outcome)| (test, Failure { outcome, holds: false })));
    Ok((failed, judged.unread))
}

fn picked_file(world: &World, scope: &Scope, id: &str, level: &str, test: &str)
    -> Result<Option<String>, cjin_runner::RunFault> {
    let Some(file) = owner_file(world, test)? else { return Ok(None) };
    if scope.owns(id, level, &file) || scope.owns_product(id, level, &file) {
        return Ok(Some(file));
    }
    if scope.runs_undeclared(id, level, &file)
        && crate::write::file_of(world, test)?.is_some_and(|folder| folder.ends_with('/') && folder != file)
    {
        return Ok(Some(file));
    }
    Ok(None)
}

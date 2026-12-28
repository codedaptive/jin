use crate::failure::Failure;
use crate::owner_file::owner_file;
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::unread::Unread;
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unsettled(world: &World, scope: &mut Scope) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
    let mut found = crate::unsettled_among::unsettled_among(world, &prefixes(world, scope))?;
    found.retain(|test| {
        world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| scope.may_hold(&case))
    });
    if scope.root {
        return scope.read_quiet_owners(world, found);
    }
    Ok(found)
}

pub(crate) fn prefixes(world: &World, scope: &Scope) -> Vec<String> {
    if !scope.root {
        let paths: Vec<_> = scope.zones.iter().flat_map(|zone| &scope.node(zone).paths).collect();
        return prefixes_of(world, &paths, false);
    }
    if world.config.levels.first().is_some_and(|level| scope.repo_levels.contains(level)) {
        return prefixes_of(world, &[], true);
    }
    let mut files: BTreeSet<String> = scope.tree.unzoned().into_iter().map(String::from).collect();
    files.extend(scope.changed.values().flat_map(|change| &change.files)
        .filter(|file| scope.states.file(file) == ABSENT).cloned());
    let mut paths: Vec<_> = scope.tree.children(ROOT).into_iter().flat_map(|zone| &zone.paths).collect();
    paths.extend(scope.declared.iter().filter(|(_, level)| scope.repo_levels.contains(level)).map(|(file, _)| file));
    let folders = crate::folder_prefixes::folder_prefixes(&world.config.runners, &files.iter().collect::<Vec<_>>());
    paths.extend(&files);
    let mut out = prefixes_of(world, &paths, false);
    out.extend(folders);
    out.sort_unstable();
    out.dedup();
    out
}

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
        .map(|(case, answer)| (case.id, Failure { outcome: answer.outcome, holds: true, result_id: Some(answer.result_id) })).collect();
    failed.extend(judged.not_shown.into_iter().map(|(test, outcome)| (test, Failure { outcome, holds: false, result_id: None })));
    Ok((failed, judged.unread))
}

fn picked_file(world: &World, scope: &Scope, id: &str, level: &str, test: &str)
    -> Result<Option<String>, cjin_runner::RunFault> {
    let Some(file) = owner_file(world, test)? else { return Ok(None) };
    if scope.owns(id, level, &file) || scope.owns_product(id, level, &file) {
        return Ok(Some(file));
    }
    if !file.ends_with('/') && scope.runs_undeclared(id, level, &file) {
        return Ok(Some(file));
    }
    Ok(None)
}

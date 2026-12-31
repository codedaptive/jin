use crate::{scope::Scope, World};
use cjin_cases::path_within;
use cjin_nodes::ROOT;
use cjin_rows::{ABSENT, WT};
use cjin_runner::RunFault;
use std::collections::BTreeSet;

pub(crate) fn uncovered(
    world: &World, scope: &Scope, reach: Option<&dyn Fn(&str) -> Option<bool>>, only: Option<&BTreeSet<String>>,
) -> Result<Vec<(String, String, Option<String>)>, RunFault> {
    let files: BTreeSet<_> = scope.changed.values().flat_map(|change| &change.files)
        .chain(&scope.moved)
        .filter(|file| only.is_none_or(|only| only.contains(file.as_str())))
        .filter(|file| matches!(file.rsplit_once('.'), Some((_, "rs" | "py" | "swift"))))
        .filter(|file| scope.admits(file, None) && scope.states.file(file) != ABSENT)
        .collect();
    let mut found = Vec::new();
    for file in files {
        let line = match covered(world, scope, file, reach)? {
            Some(true) => continue,
            Some(false) => Some(uncovered_line(file)),
            None => None,
        };
        found.push((scope.zone_of(file).unwrap_or_else(|| ROOT.to_string()), file.clone(), line));
    }
    Ok(found)
}

fn uncovered_line(file: &str) -> String {
    let runner = if file.ends_with(".swift") {
        "a swift runner with a root at its package"
    } else {
        "a runner of its kind whose roots hold it"
    };
    format!("{file}: no runner lists tests for it. Fix: declare {runner}, or add its folder to a runner's roots in jin.toml.")
}

fn covered(world: &World, scope: &Scope, file: &str, reach: Option<&dyn Fn(&str) -> Option<bool>>) -> Result<Option<bool>, RunFault> {
    let runners = &world.config.runners;
    let rooted = |path: &str| runners.iter().flat_map(|r| &r.roots).any(|root| path_within(&root.path, path));
    if rooted(file) || file.ends_with(".py") && runners.iter().any(|r| r.kind == "pytest") {
        return Ok(Some(true));
    }
    let listed = |test: &str| runners.iter().any(|r| r.lists(test));
    let mut unknown = false;
    if let Some(places_tests) = reach {
        for test in scope.reach_of(world, file)?.iter().filter(|test| listed(test)) {
            match places_tests(test) {
                Some(true) => return Ok(Some(true)),
                Some(false) => {}
                None => unknown = true,
            }
        }
    }
    let declared = |(test, _): (String, String)| listed(&test);
    let readers = world.store.readers(WT, file).map_err(|e| format!("4:{e}"))?;
    if readers.into_iter().any(declared)
        || world.store.built_from(WT, file, None).map_err(|e| format!("4:{e}"))?.into_iter().any(declared) {
        return Ok(Some(true));
    }
    Ok((!unknown).then_some(false))
}

use crate::{scope::Scope, World};
use cjin_cases::path_within;
use cjin_nodes::ROOT;
use cjin_rows::{ABSENT, WT};
use std::collections::BTreeSet;

pub(crate) fn uncovered(world: &World, scope: &Scope, reach: bool) -> Result<Vec<(String, String, String)>, cjin_runner::RunFault> {
    let files: BTreeSet<_> = scope.changed.values().flat_map(|change| &change.files)
        .chain(&scope.moved)
        .filter(|file| matches!(file.rsplit_once('.'), Some((_, "rs" | "py" | "swift"))))
        .filter(|file| scope.admits(file, None) && scope.states.file(file) != ABSENT)
        .collect();
    let mut found = Vec::new();
    for file in files {
        if covered(world, scope, file, reach)? {
            continue;
        }
        let runner = if file.ends_with(".swift") {
            "a swift runner with a root at its package"
        } else {
            "a runner of its kind whose roots hold it"
        };
        found.push((
            scope.zone_of(file).unwrap_or_else(|| ROOT.to_string()),
            file.clone(),
            format!("{file}: no runner lists tests for it. Fix: declare {runner}, or add its folder to a runner's roots in jin.toml."),
        ));
    }
    Ok(found)
}

fn covered(world: &World, scope: &Scope, file: &str, reach: bool) -> Result<bool, cjin_runner::RunFault> {
    let runners = &world.config.runners;
    let rooted = |path: &str| runners.iter().flat_map(|r| &r.roots).any(|root| path_within(&root.path, path));
    if rooted(file) || file.ends_with(".py") && runners.iter().any(|r| r.kind == "pytest") {
        return Ok(true);
    }
    let listed = |test: &str| runners.iter().any(|r| r.lists(test));
    if reach && scope.reach_of(world, file)?.iter().any(|test| listed(test)) {
        return Ok(true);
    }
    let declared = |(test, _): (String, String)| listed(&test);
    let readers = world.store.readers(WT, file).map_err(|e| format!("4:{e}"))?;
    if readers.into_iter().any(declared) {
        return Ok(true);
    }
    Ok(world.store.built_from(WT, file, None).map_err(|e| format!("4:{e}"))?.into_iter().any(declared))
}

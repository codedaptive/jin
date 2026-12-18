use crate::{scope::Scope, World};
use cjin_cases::{path_within, TestCase};
use cjin_rows::{ABSENT, WT};
use std::collections::BTreeSet;

pub(crate) fn uncovered(world: &World, scope: &Scope) -> Result<Vec<String>, String> {
    let files: BTreeSet<_> = scope.changed.values().flat_map(|change| &change.files)
        .chain(&scope.moved)
        .filter(|file| matches!(file.rsplit_once('.'), Some((_, "rs" | "py" | "swift"))))
        .filter(|file| scope.admits(file, None) && scope.states.file(file) != ABSENT)
        .collect();
    let mut lines = Vec::new();
    for file in files {
        if covered(world, scope, file)? {
            continue;
        }
        let runner = if file.ends_with(".swift") {
            "a swift runner with a root at its package"
        } else {
            "a runner of its kind whose roots hold it"
        };
        lines.push(format!("{file}: no runner lists tests for it. Fix: declare {runner}, or add its folder to a runner's roots in jin.toml."));
    }
    Ok(lines)
}

fn covered(world: &World, scope: &Scope, file: &str) -> Result<bool, String> {
    let runners = &world.config.runners;
    let rooted = |path: &str| runners.iter().flat_map(|r| &r.roots).any(|root| path_within(&root.path, path));
    if rooted(file) || file.ends_with(".py") && runners.iter().any(|r| r.kind == "pytest") {
        return Ok(true);
    }
    if scope.reach_of(world, file)?.iter().any(|test| rooted(test)) {
        return Ok(true);
    }
    let declared = |(test, _): (String, String)| runners.iter().any(|r| TestCase::parse(&test, r).is_some());
    let readers = world.store.readers(WT, file).map_err(|e| format!("4:{e}"))?;
    if readers.into_iter().any(declared) {
        return Ok(true);
    }
    Ok(world.store.built_from(WT, file, None).map_err(|e| format!("4:{e}"))?.into_iter().any(declared))
}

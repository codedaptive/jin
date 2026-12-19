use crate::{scope::Scope, World};
use cjin_cases::path_within;
use cjin_report::{Fault, Report};
use cjin_rows::{ABSENT, WT};
use std::collections::BTreeSet;

pub(crate) fn refuse_uncovered(world: &World, scope: &Scope, plan: bool, report: &mut Report) -> Result<bool, String> {
    let lines = uncovered(world, scope)?;
    if lines.is_empty() {
        return Ok(false);
    }
    report.plan = plan;
    report.total_unknown = true;
    report.findings.extend(lines);
    report.fault = Some(Fault {
        reason: "no-runner".into(),
        slower_path: "declare a runner of the file's kind whose roots hold it (for Swift, a root at its package), \
                      or add its folder to a runner's roots in jin.toml.".into(),
    });
    Ok(true)
}

fn uncovered(world: &World, scope: &Scope) -> Result<Vec<String>, String> {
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
        lines.push(format!("{file}: no runner lists tests for it."));
    }
    Ok(lines)
}

fn covered(world: &World, scope: &Scope, file: &str) -> Result<bool, String> {
    let runners = &world.config.runners;
    let rooted = |path: &str| runners.iter().flat_map(|r| &r.roots).any(|root| path_within(&root.path, path));
    if rooted(file) || file.ends_with(".py") && runners.iter().any(|r| r.kind == "pytest") {
        return Ok(true);
    }
    let listed = |test: &str| runners.iter().any(|r| r.lists(test));
    if scope.reach_of(world, file)?.iter().any(|test| listed(test)) {
        return Ok(true);
    }
    let declared = |(test, _): (String, String)| listed(&test);
    let readers = world.store.readers(WT, file).map_err(|e| format!("4:{e}"))?;
    if readers.into_iter().any(declared) {
        return Ok(true);
    }
    Ok(world.store.built_from(WT, file, None).map_err(|e| format!("4:{e}"))?.into_iter().any(declared))
}

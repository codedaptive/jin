use crate::{scope::Scope, World};
use cjin_cases::path_within;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::{ABSENT, WT};
use std::collections::BTreeSet;

pub(crate) fn refuse_uncovered(world: &World, scope: &Scope, report: &mut Report) -> Result<BTreeSet<String>, String> {
    let found = uncovered(world, scope)?;
    if found.is_empty() {
        return Ok(BTreeSet::new());
    }
    report.total_unknown = true;
    let mut fault = cjin_cases::ToolFault::new(
        "no-runner",
        "a runner of the file's kind whose roots hold it (for Swift, a root at its package), or the file's folder added to a runner's roots",
    );
    let mut nodes = BTreeSet::new();
    for (file, line) in found {
        nodes.insert(scope.zone_of(&file).unwrap_or_else(|| ROOT.to_string()));
        fault.paths.push(file);
        report.findings.push(line);
    }
    report.add_fault(fault);
    Ok(nodes)
}

fn uncovered(world: &World, scope: &Scope) -> Result<Vec<(String, String)>, String> {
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
        lines.push((file.clone(), format!("{file}: no runner lists tests for it. Fix: declare {runner}, or add its folder to a runner's roots in jin.toml.")));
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

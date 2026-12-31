use crate::builds_from_once::BuildsFromOnce;
use crate::held::Held;
use crate::owner_file::owner_file;
use crate::prove::Run;
use crate::scope::Changed;
use crate::stored::stored;
use cjin_cases::TestCase;
use cjin_runner::RunFault;
use cjin_store::{HeldTest, Receipt};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn carry_tests(
    run: &Run, changed: &Changed, receipt: &Receipt, held: &Held, files: &BTreeMap<String, String>,
    test_file: impl Fn(&str) -> Result<Option<String>, RunFault>, tests: &mut BTreeMap<String, HeldTest>,
) -> Result<bool, RunFault> {
    let (world, scope) = (run.world, &run.scope);
    let once = BuildsFromOnce::new(world.config, world.runners);
    let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).map(String::as_str).collect();
    let mut seen = BTreeMap::new();
    let mut omitted = false;
    let mut candidates = BTreeMap::new();
    let unreached = |name: &str| !tests.contains_key(name) && !held.dropped.contains(name) && !held.ignored.contains(name);
    for test in receipt.tests.iter().filter(|test| unreached(&test.test)) {
        let name = test.test.as_str();
        let Some(file) = test_file(name)? else { continue };
        if run.picked_uncollected.contains(&file) {
            omitted = true;
            continue;
        }
        let owner = if file.ends_with('/') {
            if renewed_input(run, &once, name, &renewed) { continue; }
            owner_file(world, name)?
        } else {
            Some(file.clone())
        };
        let listed_without = !files.contains_key(name) && files.values().any(|f| f == &file);
        let elsewhere = owner.as_ref().is_some_and(|f| scope.declared.get(f).is_some_and(|l| l != &receipt.level));
        if !renewed.contains(file.as_str())
            && !crate::holder_renewed::holder_renewed(world, scope, receipt, &renewed, owner.as_deref(), &mut seen)?
            && !listed_without && !elsewhere
        {
            candidates.insert(test.test.clone(), file);
        }
    }
    let carried = holding_results(run, changed, receipt, &candidates)?;
    omitted |= carried.len() != candidates.len();
    tests.extend(carried.into_iter().map(|test| (test.test.clone(), test)));
    Ok(omitted)
}

fn renewed_input(run: &Run, once: &BuildsFromOnce, test: &str, renewed: &BTreeSet<&str>) -> bool {
    let Some(case) = run.world.config.runners.iter().find_map(|r| TestCase::parse(test, r)) else { return false };
    renewed.iter().any(|file| once.ask(&case, file) == Some(true))
}

fn holding_results(
    run: &Run, changed: &Changed, receipt: &Receipt, candidates: &BTreeMap<String, String>,
) -> Result<Vec<HeldTest>, RunFault> {
    let cases: Vec<_> = candidates.keys().filter_map(|name| {
        run.world.config.runners.iter().find_map(|runner| TestCase::parse(name, runner)).map(|case| (case, Vec::new()))
    }).collect();
    if cases.is_empty() || run.missing.unusable() {
        return Ok(Vec::new());
    }
    let judged = stored(run.world, &run.scope, &receipt.node, &receipt.level, changed, cases, candidates)?;
    if run.missing.unusable() {
        return Ok(Vec::new());
    }
    Ok(judged.answered.into_iter().filter(|(_, answer)| answer.outcome == "pass")
        .map(|(case, answer)| HeldTest { test: case.id, result: answer.result_id, outcome: answer.outcome }).collect())
}

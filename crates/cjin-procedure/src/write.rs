use crate::builds_from_once::BuildsFromOnce;
use crate::caller_env_now::caller_env_now;
use crate::config_digest_now::config_digest_now;
use crate::failing::{failing, prefixes_of};
use crate::holds::broken;
use cjin_discovery::MissingStore;
use crate::prove::Run;
use crate::scope::{Changed, Scope};
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::{Row, OUT};
use cjin_store::{HeldTest, Receipt, REFUSED_RECEIPT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) struct Held {
    pub untold: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub dropped: BTreeSet<String>,
    pub results: Vec<HeldTest>,
    pub whole: BTreeSet<String>,
    pub rows: Vec<Row>,
    pub children: Vec<String>,
    pub full: bool,
    pub left_out: usize,
}

pub(crate) fn write(run: &Run, id: &str, level: &str, changed: &Changed, held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, cjin_runner::RunFault> {
    let (world, scope) = (run.world, &run.scope);
    let (code, node_files) = scope.code(id);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    let test_file = |test: &str| files.get(test).map_or_else(|| file_of(world, test), |f| Ok(Some(f.clone())));
    let uncollected = |file: &String| run.picked_uncollected.contains(file);
    let mut omitted = false;
    let mut complete = held.full;
    if let Some(receipt) = &changed.receipt {
        let once = BuildsFromOnce::new(world.config, world.runners);
        let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).map(String::as_str).collect();
        let mut seen = BTreeMap::new();
        for test in receipt.tests.iter().filter(|test| !held.dropped.contains(&test.test) && !held.ignored.contains(&test.test)) {
            let file = test_file(&test.test)?;
            if file.as_ref().is_some_and(uncollected) { omitted = true; continue; }
            let owner = if file.as_deref().is_some_and(|f| f.ends_with('/')) {
                if renewed_input(world, &once, &test.test, &renewed) { continue; }
                owner_file(world, &test.test)?
            } else {
                file.clone()
            };
            let listed_without = files.values().any(|f| Some(f) == file.as_ref()) && !files.contains_key(&test.test);
            let elsewhere = owner.as_deref().is_some_and(|f| scope.declared.get(f).is_some_and(|l| l != level));
            if file.as_deref().is_some_and(|f| !renewed.contains(f))
                && !crate::holder_renewed::holder_renewed(world, scope, receipt, &renewed, owner.as_deref(), &mut seen)?
                && !listed_without
                && !elsewhere
            {
                tests.insert(test.test.clone(), test.clone());
            }
        }
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
        complete |= receipt.complete && held.left_out == 0;
    }
    for test in held.results.into_iter().filter(|t| !held.ignored.contains(&t.test)) {
        if test_file(&test.test)?.as_ref().is_some_and(uncollected) { omitted = true; continue; }
        tests.insert(test.test.clone(), test);
    }
    let mut unheld = false;
    for (test, file) in files {
        if held.ignored.contains(test) || tests.contains_key(test) {
            continue;
        }
        unheld = if held.untold.contains(test) {
            scope.runs_undeclared(id, level, file)
        } else {
            let owner = if file.ends_with('/') {
                owner_file(world, test)?.unwrap_or_else(|| file.clone())
            } else {
                file.clone()
            };
            crate::held_here::held_here(scope, id, level, file, &owner)
        };
        if unheld {
            break;
        }
    }
    if (unheld && !held.full) || omitted {
        complete = false;
    }
    let built: Vec<(String, String)> = held.rows.iter().filter(|r| cjin_rows::is_build_group(r)).map(|r| (r.name.clone(), r.hash.clone())).collect();
    let members = world.store.groups_of(&built).map_err(|e| format!("4:{e}"))?;
    let rows = held.rows.iter().chain(members.values().flatten());
    for row in rows.filter(|r| r.kind == OUT && world.rows.declared_outside(Path::new(&r.name))) {
        outside.insert(row.name.clone(), String::new());
    }
    for (path, hash) in &mut outside {
        *hash = world.rows.now(OUT, path).hash;
    }
    let mut below: BTreeSet<String> = held.children.into_iter().collect();
    let kept = if id == ROOT { kept_children(world, run.missing, scope, &run.ignored)? } else { Vec::new() };
    below.extend(kept.iter().cloned());
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete;
    match world.store.save_receipt_with_config(&receipt, &caller_env_now(world), &config_digest_now(world)) {
        Ok(saved) => {
            if !kept.is_empty() {
                world.store.hold_answered(&[], &kept, &[]).map_err(|e| format!("4:{e}"))?;
            }
            Ok(Ok(saved))
        }
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(cjin_runner::RunFault::Failed(format!("4:{why}"))),
    }
}

fn renewed_input(world: &World, once: &BuildsFromOnce, test: &str, renewed: &BTreeSet<&str>) -> bool {
    let Some(case) = world.config.runners.iter().find_map(|r| TestCase::parse(test, r)) else { return false };
    renewed.iter().any(|file| once.ask(&case, file) == Some(true))
}

fn kept_children(world: &World, missing: &MissingStore, scope: &Scope, ignored: &BTreeSet<String>) -> Result<Vec<String>, cjin_runner::RunFault> {
    let error = |e: String| format!("4:{e}");
    let Some(top) = scope.zone_levels.last() else { return Ok(Vec::new()) };
    let mut kept = Vec::new();
    'zones: for zone in scope.tree.children(ROOT).into_iter().filter(|z| !scope.zones.contains(&z.id)) {
        let Some(receipt) = world.store.receipt_for(&zone.id, top, &scope.code(&zone.id).0).map_err(error)? else { continue };
        if broken(world, missing, &receipt)?.is_some() { continue; }
        let prefixes = prefixes_of(world, &zone.paths.iter().collect::<Vec<_>>(), false);
        let mut unsettled = crate::unsettled_among::unsettled_among(world, &prefixes)?;
        unsettled.retain(|test| !ignored.contains(test));
        for level in &scope.zone_levels {
            let changed = scope.changed.get(&(zone.id.clone(), level.clone())).cloned().unwrap_or_default();
            if !failing(world, scope, &zone.id, level, &changed, &unsettled)?.0.is_empty() { continue 'zones; }
        }
        kept.push(receipt.id());
    }
    Ok(kept)
}

pub(crate) fn file_of(world: &World, test: &str) -> Result<Option<String>, cjin_runner::RunFault> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            return world.runners.runner(&runner.kind).file_of(&case).map(Some);
        }
    }
    Ok(None)
}

pub(crate) fn owner_file(world: &World, test: &str) -> Result<Option<String>, cjin_runner::RunFault> {
    crate::owner_of::owner_of(world.config, world.runners, test, true)
}

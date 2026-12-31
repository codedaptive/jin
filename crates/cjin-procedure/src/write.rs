use crate::caller_env_now::caller_env_now;
use crate::config_digest_now::config_digest_now;
use crate::failing::{failing, prefixes_of};
use crate::held::Held;
use crate::holds::broken;
use crate::owner_file::owner_file;
use crate::prove::Run;
use crate::scope::Changed;
use crate::{store_write_fault::store_write_fault, World};
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::OUT;
use cjin_store::{HeldTest, Receipt, REFUSED_RECEIPT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn write(run: &Run, id: &str, level: &str, changed: &Changed, mut held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, cjin_runner::RunFault> {
    let (world, scope) = (run.world, &run.scope);
    let (code, node_files) = scope.code(id);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    let test_file = |test: &str| files.get(test).map_or_else(|| file_of(world, test), |f| Ok(Some(f.clone())));
    let mut omitted = false;
    let mut complete = held.full;
    for test in held.results.drain(..).filter(|t| !held.ignored.contains(&t.test)) {
        if test_file(&test.test)?.is_some_and(|file| run.picked_uncollected.contains(&file)) {
            omitted = true;
            continue;
        }
        tests.insert(test.test.clone(), test);
    }
    if let Some(receipt) = &changed.receipt {
        omitted |= crate::carry_tests::carry_tests(run, changed, receipt, &held, files, test_file, &mut tests)?;
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
        complete |= receipt.complete && held.left_out == 0;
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
    let kept = if id == ROOT { kept_children(run)? } else { Vec::new() };
    below.extend(kept.iter().cloned());
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete;
    match world.store.save_receipt_with_config(&receipt, &caller_env_now(world), &config_digest_now(world)) {
        Ok(saved) => {
            run.hold_results(&[], &kept)?;
            Ok(Ok(saved))
        }
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(cjin_runner::RunFault::Failed(store_write_fault(&why))),
    }
}

fn kept_children(run: &Run) -> Result<Vec<String>, cjin_runner::RunFault> {
    let (world, missing, scope, ignored) = (run.world, run.missing, &run.scope, &run.ignored);
    let error = |e: String| format!("4:{e}");
    let Some(top) = scope.zone_levels.last() else { return Ok(Vec::new()) };
    let mut kept = Vec::new();
    'zones: for zone in scope.tree.children(ROOT).into_iter().filter(|z| !scope.zones.contains(&z.id)) {
        let Some(receipt) = world.store.receipt_for(&zone.id, top, &scope.code(&zone.id).0).map_err(error)? else { continue };
        world.rows.outside_fault().map_or(Ok(()), Err)?;
        if broken(world, missing, &receipt)?.is_some() { continue; }
        let prefixes = prefixes_of(world, &zone.paths.iter().collect::<Vec<_>>(), false);
        let mut unsettled = crate::unsettled_among::unsettled_among(world, &prefixes)?;
        unsettled.retain(|test| !ignored.contains(test));
        for level in &scope.zone_levels {
            let changed = scope.changed.get(&(zone.id.clone(), level.clone())).cloned().unwrap_or_default();
            let (failed, _) = failing(world, scope, &zone.id, level, &changed, &unsettled)?;
            if !failed.is_empty() {
                let ids: Vec<_> = failed.into_iter().filter_map(|(_, f)| f.result_id).collect();
                run.hold_results(&ids, &[])?;
                continue 'zones;
            }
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

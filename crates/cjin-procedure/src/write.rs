use crate::failing::{failing, prefixes_of};
use crate::holds::broken;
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
    pub left: BTreeSet<String>,
    pub left_tests: BTreeSet<String>,
}

pub(crate) fn write(run: &Run, id: &str, level: &str, changed: &Changed, held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, String> {
    let (world, scope) = (run.world, &run.scope);
    let (code, mut node_files) = scope.code(id);
    crate::mark_left::mark_left(&mut node_files, &held.left, &scope.left_out, &scope.left_out_folders);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    let mut complete = held.full;
    if let Some(receipt) = &changed.receipt {
        let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).chain(&held.left).map(String::as_str).collect();
        for test in receipt.tests.iter().filter(|test|
            !held.dropped.contains(&test.test) && !held.ignored.contains(&test.test) && !held.left_tests.contains(&test.test)) {
            let file = match files.get(&test.test) {
                Some(file) => Some(file.clone()),
                None => file_of(world, &test.test)?,
            };
            let owner = if file.as_deref().is_some_and(|f| f.ends_with('/')) {
                if renewed_input(world, &test.test, &renewed) {
                    continue;
                }
                owner_file(world, scope, &test.test)?
            } else {
                file.clone()
            };
            let listed_without = files.values().any(|f| Some(f) == file.as_ref()) && !files.contains_key(&test.test);
            let elsewhere = owner.as_deref().is_some_and(|f| scope.declared.get(f).is_some_and(|l| l != level));
            if file.as_deref().is_some_and(|f| !renewed.contains(f))
                && owner.as_deref().is_none_or(|f| !renewed.contains(f))
                && !listed_without
                && !elsewhere
            {
                tests.insert(test.test.clone(), test.clone());
            }
        }
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
        complete |= receipt.complete && held.left_out == 0;
    }
    tests.extend(held.results.into_iter().filter(|t| !held.ignored.contains(&t.test)).map(|t| (t.test.clone(), t)));
    let mut unheld = false;
    for (test, file) in files {
        if held.ignored.contains(test) || tests.contains_key(test) {
            continue;
        }
        unheld = if held.untold.contains(test) {
            scope.runs_undeclared(id, level, file)
        } else {
            let owner = if file.ends_with('/') {
                owner_file(world, scope, test)?.unwrap_or_else(|| file.clone())
            } else {
                file.clone()
            };
            scope.owns(id, level, &owner) || scope.owns_product(id, level, file)
                || scope.undeclared.contains(&owner) && scope.runs_undeclared(id, level, &owner)
        };
        if unheld {
            break;
        }
    }
    if unheld && !held.full {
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
    if id == ROOT {
        below.extend(kept_children(world, scope, &run.ignored)?);
    }
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete && held.left.is_empty()
        && crate::children_complete::children_complete(world.store, &receipt.children)?;
    match world.store.save_receipt_with_caller_env(&receipt, &crate::caller_env_now::caller_env_now(world)) {
        Ok(saved) => Ok(Ok(saved)),
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(format!("4:{why}")),
    }
}

fn renewed_input(world: &World, test: &str, renewed: &BTreeSet<&str>) -> bool {
    let Some((runner, case)) = world.config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { return false };
    renewed.iter().any(|file| world.runners.runner(&runner.kind).builds_from(&case, file) == Some(true))
}

fn kept_children(world: &World, scope: &Scope, ignored: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let error = |e: String| format!("4:{e}");
    let Some(top) = scope.zone_levels.last() else { return Ok(Vec::new()) };
    let mut kept = Vec::new();
    'zones: for zone in scope.tree.children(ROOT).into_iter().filter(|z| !scope.zones.contains(&z.id)) {
        let Some(receipt) = world.store.receipt_for(&zone.id, top, &scope.code(&zone.id).0).map_err(error)? else { continue };
        if broken(world, &receipt)?.is_some() { continue; }
        let prefixes = prefixes_of(world, &zone.paths.iter().collect::<Vec<_>>(), false);
        let mut unsettled = crate::unsettled_among::unsettled_among(world, &prefixes)?;
        unsettled.retain(|test| !ignored.contains(test));
        for level in &scope.zone_levels {
            let changed = scope.changed.get(&(zone.id.clone(), level.clone())).cloned().unwrap_or_default();
            if !failing(world, scope, &zone.id, level, &changed, &unsettled)?.is_empty() { continue 'zones; }
        }
        kept.push(receipt.id());
    }
    Ok(kept)
}

pub(crate) fn file_of(world: &World, test: &str) -> Result<Option<String>, String> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            return world.runners.runner(&runner.kind).file_of(&case).map(Some);
        }
    }
    Ok(None)
}

pub(crate) fn owner_file(world: &World, scope: &Scope, test: &str) -> Result<Option<String>, String> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            let kind = world.runners.runner(&runner.kind);
            let file = kind.file_of(&case)?;
            if file.ends_with('/') {
                if let Some(holder) = kind.holder_of(&case).filter(|h| scope.declared.contains_key(h)) {
                    return Ok(Some(holder));
                }
            }
            return Ok(Some(file));
        }
    }
    Ok(None)
}

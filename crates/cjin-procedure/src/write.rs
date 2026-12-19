use crate::scope::{Changed, Scope};
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::{Row, OUT};
use cjin_store::{HeldTest, Receipt, REFUSED_RECEIPT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) struct Held {
    pub ignored: BTreeSet<String>,
    pub dropped: BTreeSet<String>,
    pub results: Vec<HeldTest>,
    pub whole: BTreeSet<String>,
    pub rows: Vec<Row>,
    pub children: Vec<String>,
    pub full: bool,
    pub left_out: usize,
    pub left: BTreeSet<String>,
}

pub(crate) fn write(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, String> {
    let (code, mut node_files) = scope.code(id);
    crate::mark_left::mark_left(&mut node_files, &held.left);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    let mut complete = held.full;
    if let Some(receipt) = &changed.receipt {
        let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).chain(&held.left).map(String::as_str).collect();
        for test in receipt.tests.iter().filter(|test| !held.dropped.contains(&test.test) && !held.ignored.contains(&test.test)) {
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
        if !held.ignored.contains(test) && !tests.contains_key(test) {
            let owner = if file.ends_with('/') {
                owner_file(world, scope, test)?.unwrap_or_else(|| file.clone())
            } else {
                file.clone()
            };
            if scope.owns(id, level, &owner) || scope.owns_product(id, level, file)
                || scope.undeclared.contains(&owner) && scope.runs_undeclared(id, level, &owner) {
                unheld = true;
                break;
            }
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
    add_folders(&mut outside, world.rows.declared_outside_rows());
    for (path, hash) in &mut outside {
        *hash = world.rows.now(OUT, path).hash;
    }
    let mut below: BTreeSet<String> = held.children.into_iter().collect();
    if id == ROOT {
        below.extend(kept_children(world, scope)?);
    }
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete && held.left.is_empty();
    match world.store.save_receipt(&receipt) {
        Ok(saved) => Ok(Ok(saved)),
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(format!("4:{why}")),
    }
}

fn renewed_input(world: &World, test: &str, renewed: &BTreeSet<&str>) -> bool {
    let Some((runner, case)) = world.config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { return false };
    renewed.iter().any(|file| world.runners.runner(&runner.kind).builds_from(&case, file) == Some(true))
}

fn add_folders(outside: &mut BTreeMap<String, String>, declared: Vec<Row>) {
    let folders: Vec<_> = declared.into_iter()
        .filter(|row| outside.keys().any(|p| *p != row.name && Path::new(p).starts_with(&row.name)))
        .map(|row| row.name)
        .collect();
    outside.extend(folders.into_iter().map(|name| (name, String::new())));
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod write_tests;

fn kept_children(world: &World, scope: &Scope) -> Result<Vec<String>, String> {
    let error = |e: String| format!("4:{e}");
    let Some(top) = scope.zone_levels.last() else { return Ok(Vec::new()) };
    let mut kept = Vec::new();
    for zone in scope.tree.children(ROOT).into_iter().filter(|z| !scope.zones.contains(&z.id)) {
        if let Some(receipt) = world.store.receipt_for(&zone.id, top, &scope.code(&zone.id).0).map_err(error)? {
            kept.push(receipt.id());
        }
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

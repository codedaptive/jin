use crate::builds_from_once::BuildsFromOnce;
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
    pub carried: BTreeMap<String, HeldTest>,
    pub results: Vec<HeldTest>,
    pub whole: BTreeSet<String>,
    pub rows: Vec<Row>,
    pub children: Vec<String>,
    pub other_files: BTreeMap<String, String>,
    pub covered: bool,
    pub left_out: usize,
}

pub(crate) fn write(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, String> {
    let (code, node_files) = scope.code(id);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    if let Some(receipt) = &changed.receipt {
        let once = BuildsFromOnce::new(world);
        let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).map(String::as_str).collect();
        let mut seen = BTreeMap::new();
        for test in receipt.tests.iter().filter(|test| !held.dropped.contains(&test.test) && !held.ignored.contains(&test.test)) {
            let file = match files.get(&test.test) {
                Some(file) => Some(file.clone()),
                None => file_of(world, &test.test)?,
            };
            let owner = if file.as_deref().is_some_and(|f| f.ends_with('/')) {
                if renewed_input(world, &once, &test.test, &renewed) {
                    continue;
                }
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
    }
    tests.extend(held.carried.into_iter().filter(|(id, _)| !held.dropped.contains(id) && !held.ignored.contains(id)));
    tests.extend(held.results.into_iter().filter(|t| !held.ignored.contains(&t.test)).map(|t| (t.test.clone(), t)));
    let mut unheld = false;
    for (test, file) in files.iter().chain(&held.other_files) {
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
            scope.owns(id, level, &owner) || scope.owns_product(id, level, file)
                || scope.undeclared.contains(&owner) && scope.runs_undeclared(id, level, &owner)
        };
        if unheld {
            break;
        }
    }
    let inherited = changed.receipt.as_ref().is_some_and(|receipt| {
        receipt.complete && receipt.tests.iter().all(|test| tests.contains_key(&test.test))
    });
    let complete = (inherited || held.covered) && held.left_out == 0 && !unheld;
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
        below.extend(kept_children(world, scope)?);
    }
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete;
    let head = world.repo.head(world.top).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    match world.store.save_receipt_with_commit(&receipt, &crate::caller_env_now::caller_env_now(world), None, head.as_deref()) {
        Ok(saved) => Ok(Ok(saved)),
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(format!("4:{why}")),
    }
}

fn renewed_input(world: &World, once: &BuildsFromOnce, test: &str, renewed: &BTreeSet<&str>) -> bool {
    let Some(case) = world.config.runners.iter().find_map(|r| TestCase::parse(test, r)) else { return false };
    renewed.iter().any(|file| once.ask(&case, file) == Some(true))
}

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

pub(crate) fn owner_file(world: &World, test: &str) -> Result<Option<String>, String> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            let kind = world.runners.runner(&runner.kind);
            let file = kind.file_of(&case)?;
            if file.ends_with('/') {
                if let Some(holder) = kind.holder_of(&case) {
                    return Ok(Some(holder));
                }
            }
            return Ok(Some(file));
        }
    }
    Ok(None)
}

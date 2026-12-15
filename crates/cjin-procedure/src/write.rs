//! Writing a node's receipt at a level once every one of its tests there holds (rulings 9, 23, 24, 34).
use crate::scope::{Changed, Scope};
use crate::World;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_rows::{Row, OUT};
use cjin_store::{HeldTest, Receipt, REFUSED_RECEIPT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What one level leaves for its receipt: the results that hold now (test, result id, outcome), the rows of the
/// tests that ran or were answered, the receipts below it relied on, and whether every test of the node there was
/// listed and judged now (a full run), and the test files picked whole now.
pub(crate) struct Held {
    pub results: Vec<HeldTest>,
    pub whole: BTreeSet<String>,
    pub rows: Vec<Row>,
    pub children: Vec<String>,
    pub full: bool,
}

/// Saves the receipt of node `id` at `level`: Ok(Ok(id)), or Ok(Err(why)) when the store refuses it (a result it
/// holds is disputed, or a receipt below it is gone). Its tests are those of its newest receipt there, less those of
/// the files that changed or were picked whole now and those their listed file no longer holds (`files`, every listed
/// test's file), with `held.results` over them: a test the change did not reach keeps the
/// result it held. It stands for every test of its node at that level (complete) after a full run, or when the
/// receipt it continues did; otherwise for only the tests it holds. Its outside hashes are those of the declared
/// outside files its tests carry (`held.rows`, and those its newest receipt carried), read now. The repository node
/// keeps relying on the zone receipts its last receipt relied on, and on those of zones proved since (ruling 8).
pub(crate) fn write(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, held: Held,
    files: &BTreeMap<String, String>) -> Result<Result<String, String>, String> {
    let (code, node_files) = scope.code(id);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    let mut complete = held.full;
    if let Some(receipt) = &changed.receipt {
        let renewed: BTreeSet<&str> = changed.files.iter().chain(&held.whole).map(String::as_str).collect();
        for test in &receipt.tests {
            let file = match files.get(&test.test) {
                Some(file) => Some(file.clone()),
                None => file_of(world, &test.test)?,
            };
            let listed_without = files.values().any(|f| Some(f) == file.as_ref()) && !files.contains_key(&test.test);
            if file.as_deref().is_some_and(|f| !renewed.contains(f)) && !listed_without {
                tests.insert(test.test.clone(), test.clone());
            }
        }
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
        complete |= receipt.complete;
    }
    tests.extend(held.results.into_iter().map(|t| (t.test.clone(), t)));
    for row in held.rows.iter().filter(|r| r.kind == OUT && world.rows.declared_outside(Path::new(&r.name))) {
        outside.insert(row.name.clone(), String::new());
    }
    for (path, hash) in &mut outside {
        *hash = world.rows.now(OUT, path).hash;
    }
    let mut below: BTreeSet<String> = held.children.into_iter().collect();
    if id == ROOT {
        below.extend(kept_children(world, scope, changed)?);
    }
    let children = below.into_iter().map(|child| (child, "pass".to_string())).collect();
    let mut receipt = Receipt::new(id.into(), level.into(), code, node_files, outside, tests.into_values().collect(), children)?;
    receipt.complete = complete;
    match world.store.save_receipt(&receipt) {
        Ok(saved) => Ok(Ok(saved)),
        Err(why) if why.starts_with(REFUSED_RECEIPT) => Ok(Err(why[REFUSED_RECEIPT.len()..].to_string())),
        Err(why) => Err(format!("4:{why}")),
    }
}

/// The zone receipts the repository node keeps relying on beside those its zones gave this run: for a zone not
/// proved now whose files differ from the repository's receipt, its receipt for its code at the top zone level; for
/// any other zone not proved now, the receipt of it the repository's receipt relied on, while it is stored.
fn kept_children(world: &World, scope: &Scope, changed: &Changed) -> Result<Vec<String>, String> {
    let error = |e: String| format!("4:{e}");
    let Some(top) = scope.zone_levels.last() else { return Ok(Vec::new()) };
    let moved = scope.zones_of(&changed.files);
    let mut kept = Vec::new();
    for zone in moved.iter().filter(|z| !scope.zones.contains(z)) {
        if let Some(receipt) = world.store.receipt_for(zone, top, &scope.code(zone).0).map_err(error)? {
            kept.push(receipt.id());
        }
    }
    for child in changed.receipt.iter().flat_map(|r| r.children.iter()) {
        if let Some(receipt) = world.store.receipt(child).map_err(error)? {
            if !scope.zones.contains(&receipt.node) && !moved.contains(&receipt.node) {
                kept.push(child.clone());
            }
        }
    }
    Ok(kept)
}

/// The file the stored test id `test` is written in, by its runner; None when no runner of `jin.toml` owns the id.
fn file_of(world: &World, test: &str) -> Result<Option<String>, String> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            return world.runners.runner(&runner.kind).file_of(&case).map(Some);
        }
    }
    Ok(None)
}

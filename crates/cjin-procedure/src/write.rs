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
    /// How many listed tests of the node were left out, their files declaring no level (ruling 74).
    pub left_out: usize,
}

/// Saves the receipt of node `id` at `level`: Ok(Ok(id)), or Ok(Err(why)) when the store refuses it (a result it
/// holds is disputed, or a receipt below it is gone). Its tests are those of its newest receipt there, less those of
/// the files that changed or were picked whole now and those their listed file no longer holds (`files`, every listed
/// test's file), with `held.results` over them: a test the change did not reach keeps the
/// result it held. It stands for every test of its node at that level (complete) after a full run, or when the
/// receipt it continues did and every test listed now for the node at that level is among its tests, and only when no listed test of the node was left out for declaring no level (ruling 74);
/// otherwise for only the tests it holds. Its outside hashes are those of the declared
/// outside files its tests read or are built from (`held.rows` and the members of their build groups, and those its
/// newest receipt carried), read now: one changed breaks the receipt. The repository node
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
            let elsewhere = file.as_deref().is_some_and(|f| scope.declared.get(f).is_some_and(|l| l != level));
            if file.as_deref().is_some_and(|f| !renewed.contains(f)) && !listed_without && !elsewhere {
                tests.insert(test.test.clone(), test.clone());
            }
        }
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
        complete |= receipt.complete && held.left_out == 0;
    }
    tests.extend(held.results.into_iter().map(|t| (t.test.clone(), t)));
    let unheld = files.iter().any(|(test, file)| (scope.owns(id, level, file) || scope.owns_product(id, level, file)) && !tests.contains_key(test));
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
        below.extend(kept_children(world, scope)?);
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

/// The zone receipts the repository node keeps relying on beside those its zones gave this run: for every zone not
/// proved now, its receipt for the zone's code now at the top zone level, the one its last receipt relied on when
/// the zone has not changed since (a deleted file changes it). A zone with no receipt for its code now gives none:
/// the repository's tests that reach it were picked from its change.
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

/// The file the stored test id `test` is written in, by its runner; None when no runner of `jin.toml` owns the id.
pub(crate) fn file_of(world: &World, test: &str) -> Result<Option<String>, String> {
    for runner in &world.config.runners {
        if let Some(case) = TestCase::parse(test, runner) {
            return world.runners.runner(&runner.kind).file_of(&case).map(Some);
        }
    }
    Ok(None)
}

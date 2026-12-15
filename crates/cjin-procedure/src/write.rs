//! Writing a node's receipt at a level once every one of its tests there holds (rulings 9, 23, 24).
use crate::scope::{Changed, Scope};
use crate::World;
use cjin_rows::{Row, OUT};
use cjin_store::HeldTest;
use cjin_store::Receipt;
use std::collections::BTreeMap;
use std::path::Path;

/// Saves the receipt of node `id` at `level` and returns its id. Its tests are those of its newest receipt there,
/// replaced by `results` (test, result id, outcome) for the tests that ran or were answered now: a test the change did
/// not reach keeps the result it held. Its outside hashes are those of the declared outside files its tests carry
/// (`rows`, and those its newest receipt carried), read now. `children` are the receipts below it relied on.
pub(crate) fn write(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, results: Vec<HeldTest>,
    rows: &[Row], children: Vec<String>) -> Result<String, String> {
    let (code, files) = scope.code(id);
    let mut tests: BTreeMap<String, HeldTest> = BTreeMap::new();
    let mut outside: BTreeMap<String, String> = BTreeMap::new();
    if let Some(receipt) = &changed.receipt {
        tests.extend(receipt.tests.iter().map(|t| (t.test.clone(), t.clone())));
        outside.extend(receipt.outside.keys().map(|path| (path.clone(), String::new())));
    }
    tests.extend(results.into_iter().map(|t| (t.test.clone(), t)));
    for row in rows.iter().filter(|r| r.kind == OUT && world.rows.declared_outside(Path::new(&r.name))) {
        outside.insert(row.name.clone(), String::new());
    }
    for (path, hash) in &mut outside {
        *hash = world.rows.now(OUT, path).hash;
    }
    let children = children.into_iter().map(|child| (child, "pass".to_string())).collect();
    let receipt = Receipt::new(id.into(), level.into(), code, files, outside, tests.into_values().collect(), children)?;
    world.store.save_receipt(&receipt)
}

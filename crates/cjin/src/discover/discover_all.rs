//! Every current test.

use super::discover_cargo::discover_cargo;
use super::discover_pytest::discover_pytest;
use super::TestCase;
use crate::context::Context;
use crate::repo::ABSENT;
use crate::rows::{diff_rows, registration_key, WT};
use crate::store::tests_for_paths;
use crate::store::{inventories_of, save_inventory};
use ccsrv_db::Db;

/// The tests of every runner's roots. A source with a stored inventory whose registration still matches every
/// row is answered from it; any other is listed again and the new inventory recorded. Also returns the sources
/// listed again.
pub fn discover_all(ctx: &Context, db: &Db) -> Result<(Vec<TestCase>, Vec<String>), String> {
    let mut tests = Vec::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in &ctx.config.runners {
        for root in &runner.roots {
            let source = format!("{}:{root}", runner.name);
            let stored = inventories_of(db, &source)?;
            let matching = stored.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, &ctx.evaluator).is_empty());
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    super::prebuild_cargo(ctx, &to_build);
    for runner in &ctx.config.runners {
        for root in &runner.roots {
            let source = format!("{}:{root}", runner.name);
            let matching = found_stored.remove(&source).flatten();
            let ids = match matching {
                Some(inventory) => inventory.tests,
                None => {
                    let listed = match runner.kind.as_str() {
                        "pytest" => discover_pytest(ctx, runner, root),
                        _ => discover_cargo(ctx, runner, root),
                    };
                    let found = listed.map_err(|e| gone_files(ctx, db, &source, e))?;
                    save_inventory(db, &source, &registration_key(&found.rows), &found.rows, &found.tests)?;
                    relisted.push(source);
                    found.tests
                }
            };
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    Ok((tests, relisted))
}

/// A failed listing explained by deleted or renamed source files: each test registered on a worktree file that no
/// longer exists (spec 6.3). Without such a file, the listing's own error.
fn gone_files(ctx: &Context, db: &Db, source: &str, error: String) -> String {
    let Ok(stored) = inventories_of(db, source) else { return error };
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if ctx.evaluator.current(row) != ABSENT {
            continue;
        }
        for (test, _) in tests_for_paths(db, &row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    if lines.is_empty() { error } else { lines.join("\n") }
}

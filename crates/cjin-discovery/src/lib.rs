//! Reuse a matching inventory or ask its runner for a new listing.
use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_diff::diff_rows;
use cjin_rows::registration_key;
use cjin_rows::Row;
use cjin_rows::{ABSENT, WT};
use cjin_runner::Runner;
use cjin_store::Store;
/// The tests of every runner's roots. A source with a stored inventory whose registration still matches every
/// row is answered from it; any other is listed again and the new inventory recorded. Also returns the sources
/// listed again and a single finding naming ignored tests across all sources.
pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &dyn Store,
) -> Result<(Vec<TestCase>, Vec<String>, Option<String>), String> {
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in &runner.roots {
            let source = format!("{}:{root}", runner.name);
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    for runner in configs {
        for root in &runner.roots {
            let source = format!("{}:{root}", runner.name);
            let matching = found_stored.remove(&source).flatten();
            let (ids, excluded) = match matching {
                Some(inventory) => (inventory.tests, inventory.ignored),
                None => {
                    let listed = select(&runner.kind).list(runner, root);
                    let found = listed.map_err(|e| gone_files(current, db, &source, e))?;
                    db.save_inventory(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
                    relisted.push(source);
                    (found.tests, found.ignored)
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    let finding = (!ignored.is_empty()).then(|| {
        format!("{} tests are marked ignored and never run: {}", ignored.len(), ignored.into_iter().collect::<Vec<_>>().join(", "))
    });
    Ok((tests, relisted, finding))
}

/// A failed listing explained by deleted or renamed source files: each test registered on a worktree file that no
/// longer exists (spec 6.3). Without such a file, the listing's own error.
fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, source: &str, error: String) -> String {
    if error.starts_with("4:") {
        return error;
    }
    let Ok(stored) = db.inventories_of(source) else { return error };
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(row) != ABSENT {
            continue;
        }
        for (test, _) in db.tests_for_paths(&row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    if lines.is_empty() {
        error
    } else {
        format!("1:{}", lines.join("\n"))
    }
}

/// Selects the first inventory with inputs that still match. An empty registration proves nothing.
pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}

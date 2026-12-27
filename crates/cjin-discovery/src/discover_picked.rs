use crate::bounded_listing::bounded_listing;
use crate::gone_files::gone_files;
use crate::{fresh_listing, matching_inventory, MissingStore, Refused, UncollectedFile};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{registration_key, Row, UNREADABLE, WT};
use cjin_runner::{Discovery, Runner, Uncollected};
use cjin_store::Store;

pub fn discover_picked<'a>(
    configs: &[RunnerConfig], select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]), current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync), picked: &dyn Fn(&str) -> bool,
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    let db: &(dyn Store + Sync) = &MissingStore::new(db);
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            if root.failed.is_some() {
                found_stored.insert(source, None);
                continue;
            }
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.path.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    'walk: for runner in configs {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            refused.visited.push(source.clone());
            let (ids, excluded) = match found_stored.remove(&source).flatten() {
                Some(inventory) => {
                    db.hold_answered(&[], &[], &[(source, inventory.key)])?;
                    (inventory.tests, inventory.ignored)
                }
                None => {
                    let mut named = Vec::new();
                    let list = || match &root.failed {
                        Some(text) => Err(Box::new(cjin_runner::ListingError::Fatal(text.clone()))),
                        None => select(&runner.kind).list(runner, &root.path)
                            .map(|mut found| {
                                named = std::mem::take(&mut found.uncollected);
                                found
                            })
                            .map_err(Box::new),
                    };
                    let mut found = match fresh_listing::fresh_listing(&mut refused, &source, list) {
                        None => break 'walk,
                        Some(Ok(found)) => found,
                        Some(Err(error)) => {
                            tests.extend(refused.refuse_listing(*error, runner, &root.path, select(&runner.kind),
                                db, current, picked)?);
                            continue;
                        }
                    };
                    if !carry_uncollected(&mut found, named, &mut refused, &root.path, runner, db, current, &source)? {
                        db.save_inventory_needing(&source, &registration_key(&found.rows), &found.rows,
                            &found.tests, &found.ignored, None)?;
                        relisted.push(source);
                    }
                    (found.tests, found.ignored)
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

fn carry_uncollected(
    found: &mut Discovery, named: Vec<Uncollected>, refused: &mut Refused, root: &str,
    runner: &RunnerConfig, db: &dyn Store, current: &dyn Fn(&Row) -> String, source: &str,
) -> Result<bool, String> {
    let carried_readable = named.iter().any(|file| !file.unreadable);
    let mut stranded = std::collections::HashMap::<String, Vec<String>>::new();
    if carried_readable {
        let mut known = db.inventories_of(source)?;
        known.extend(crate::enclosing_inventories::enclosing_inventories(db, &runner.name, root)?);
        for (test, line) in gone_files(current, db, &known) {
            if let Some(case) = TestCase::parse(&test, runner) {
                stranded.entry(case.file()).or_default().push(line);
            }
        }
    }
    for Uncollected { path, output, unreadable } in named {
        if unreadable {
            found.rows.retain(|row| row.kind != WT || row.name != path);
            found.rows.push(Row::new(WT, path.clone(), UNREADABLE));
            refused.unreadable.push(path);
        } else {
            refused.uncollected.push(UncollectedFile {
                stranded: stranded.remove(&path).unwrap_or_default(),
                root: root.to_owned(), tool: runner.kind.clone(), path, output: bounded_listing(&output),
            });
        }
    }
    Ok(carried_readable)
}

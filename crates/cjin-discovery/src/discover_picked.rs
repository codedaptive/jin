use crate::bounded_listing::bounded_listing;
use crate::{fresh_listing, matching_inventory, MissingStore, Refused, UncollectedFile};
use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_rows::{registration_key, Row, UNREADABLE, WT};
use cjin_runner::{Discovery, ListingError, RunFault, Runner, Uncollected};
use cjin_store::{History, Inventories, UnsettledListingOutcome};
use crate::listing_attempt::ListingAttempt;
use crate::uncollected_look::UncollectedLook;
use std::time::SystemTime;

pub fn discover_picked<'a>(
    configs: &[RunnerConfig], select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]), current: &dyn Fn(&Row) -> String,
    db: &MissingStore<'_>, picked: &dyn Fn(&str) -> bool,
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in &runner.roots {
            let source = cjin_cases::source_key(&runner.name, &root.path);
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
            let source = cjin_cases::source_key(&runner.name, &root.path);
            refused.visited.push(source.clone());
            let (ids, excluded) = match found_stored.remove(&source).flatten() {
                Some(inventory) => {
                    refused.inventory_keys.insert(source.clone(), inventory.key.clone());
                    db.hold_answered(&[], &[], &[(source, inventory.key)])?;
                    if let Some(message) = inventory.failure {
                        tests.extend(refused.refuse_listing(
                            cjin_runner::ListingError::Failed { message, reads: vec![] },
                            runner, &root.path, select(&runner.kind), db, current, picked, None,
                        )?);
                        continue;
                    }
                    (inventory.tests, inventory.ignored)
                }
                None => {
                    let look = UncollectedLook { root: &root.path, runner, source: &source, db, current, picked };
                    let mut named = Vec::new();
                    let mut test_files = Vec::new();
                    let list = || match &root.failed {
                        Some(text) => Err(Box::new(ListingError::Fatal(text.clone()))),
                        None => {
                            let tool = select(&runner.kind);
                            tool.list(runner, &root.path)
                                .and_then(|mut found| {
                                    named = std::mem::take(&mut found.uncollected);
                                    test_files = files_of(&found.tests, runner, tool)?;
                                    Ok(found)
                                })
                                .map_err(Box::new)
                        }
                    };
                    let Some(listed) = fresh_listing::fresh_listing(&mut refused, &source, list) else { break 'walk };
                    let attempt = db.settlement.map(|_| ListingAttempt {
                        ended_at: SystemTime::now(),
                        builds: select(&runner.kind).take_listing_build_records(&root.path),
                    });
                    let mut found = match listed {
                        Ok(found) => found,
                        Err(error) => {
                            tests.extend(refused.refuse_listing(*error, runner, &root.path, select(&runner.kind),
                                look.db, look.current, look.picked, attempt.as_ref())?);
                            continue;
                        }
                    };
                    refused.roles.insert(source.clone(), std::mem::take(&mut found.roles));
                    if !carry_uncollected(&look, &mut found, named, &mut refused)? {
                        let key = registration_key(&found.rows);
                        match &attempt {
                            Some(attempt) => db.save_listing_unsettled(&source, &key, &found.rows, UnsettledListingOutcome::Listed {
                                tests: &found.tests, ignored: &found.ignored, needs_features: None, test_files: &test_files,
                            }, attempt.ended_at, &attempt.builds)?,
                            None => db.save_inventory_needing(&source, &key, &found.rows, &found.tests, &found.ignored, None, &test_files)?,
                        }
                        refused.inventory_keys.insert(source.clone(), key);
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

fn files_of(ids: &[String], runner: &RunnerConfig, tool: &dyn Runner) -> Result<Vec<(String, String)>, ListingError> {
    ids.iter().map(|id| {
        let incomplete = |why: &str| ListingError::Fatal(ToolFault::listing_incomplete().error(&format!("{id}: {why}")));
        let case = TestCase::parse(id, runner).ok_or_else(|| incomplete("not a test id of this runner"))?;
        match tool.file_of(&case) {
            Ok(file) => Ok((id.clone(), file)),
            Err(RunFault::Failed(why)) => {
                let cause = ToolFault::from_text(&why).and_then(|_| ToolFault::cause(&why));
                Err(incomplete(cause.as_deref().unwrap_or(&why)))
            }
            Err(stopped) => Err(stopped.into()),
        }
    }).collect()
}

fn carry_uncollected(
    look: &UncollectedLook, found: &mut Discovery, named: Vec<Uncollected>, refused: &mut Refused,
) -> Result<bool, String> {
    let UncollectedLook { runner, root, .. } = *look;
    let carried_readable = named.iter().any(|file| !file.unreadable);
    for Uncollected { path, output, unreadable } in named {
        if unreadable {
            found.rows.retain(|row| row.kind != WT || row.name != path);
            found.rows.push(Row::new(WT, path.clone(), UNREADABLE));
            refused.unreadable.push(path);
        } else {
            refused.uncollected.push(UncollectedFile {
                source: look.source.to_owned(),
                stranded: Vec::new(),
                root: root.to_owned(), tool: runner.kind.clone(), path, output: bounded_listing(&output),
            });
        }
    }
    Ok(carried_readable)
}

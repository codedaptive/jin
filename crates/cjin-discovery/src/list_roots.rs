use crate::listing_result::ListingResult;
use crate::unplaced::unplaced;
use crate::{answering::answering, enclosing::enclosing, failed_listing::failed_listing, failure_of::failure_of, gone_files::gone_files};
use crate::{refuse_failed::refuse_failed, untracked::untracked, untracked_line::untracked_line, MissingStore, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{registration_key, Row};
use cjin_runner::{Discovery, ListingError, Runner};
use cjin_store::{Store, StoredInventory};
use std::collections::{BTreeSet, HashMap};

pub(crate) fn list_roots<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
    keep_failed: bool,
    db: &(dyn Store + Sync),
) -> ListingResult {
    let missing = MissingStore::new(db);
    let db: &(dyn Store + Sync) = &missing;
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = prepare(configs, prebuild, current, tracked, db)?;
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let matching = found_stored.remove(&source).flatten();
            let (ids, excluded) = match matching {
                Some(inventory) => match failure_of(&inventory) {
                    Some(message) => {
                        refuse_failed(&mut refused, current, db, &source, message.to_string(), false)?;
                        continue;
                    }
                    None => (inventory.tests, inventory.ignored),
                },
                None => {
                    let backend = select(&runner.kind);
                    let found = match backend.list(runner, root) {
                        Ok(found) => found,
                        Err(ListingError::Fatal(error)) => {
                            fatal(&mut refused, current, db, &source, error)?;
                            continue;
                        }
                        Err(ListingError::Failed { message, reads }) => {
                            failed_listing(&mut refused, current, db, &source, (message, reads), tracked, keep_failed)?;
                            continue;
                        }
                        Err(ListingError::Pending { message, mut tests, .. }) => {
                            refused.failed.push(source.clone());
                            let stored = db.inventories_of(&source)?;
                            let mut known = stored.clone();
                            for folder in enclosing(root) {
                                known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                            }
                            let diagnosis = gone_files(current, db, &known, message);
                            tests.extend(stored.into_iter().flat_map(|inv| inv.tests));
                            pending(&mut refused, runner, &source, diagnosis, tests);
                            continue;
                        }
                    };
                    keep(db, &source, &found, tracked, &mut refused, runner, backend)?;
                    relisted.push(source);
                    (found.tests, found.ignored)
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    refused.store = missing.said();
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

fn prepare(
    configs: &[RunnerConfig],
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
    db: &dyn Store,
) -> Result<HashMap<String, Option<StoredInventory>>, String> {
    let mut found_stored = HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let matching = answering(db, &source, current, tracked, true)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    Ok(found_stored)
}

fn pending(refused: &mut Refused, runner: &RunnerConfig, source: &str, diagnosis: String, tests: Vec<String>) {
    let reason = if let Some(finding) = diagnosis.strip_prefix("1:") {
        refused.findings.push(finding.to_owned());
        finding.to_owned()
    } else {
        let reason = format!("{source}: {diagnosis}");
        refused.messages.push(reason.clone());
        reason
    };
    let mut seen = BTreeSet::new();
    refused.pending.extend(tests.iter().filter(|id| seen.insert(*id))
        .filter_map(|id| TestCase::parse(id, runner)).map(|case| (case, vec![reason.clone()])));
}

fn keep(
    db: &dyn Store,
    source: &str,
    found: &Discovery,
    tracked: &dyn Fn(&str) -> bool,
    refused: &mut Refused,
    config: &RunnerConfig,
    runner: &dyn Runner,
) -> Result<(), String> {
    let files: BTreeSet<_> = untracked(&found.rows, tracked).collect();
    if !files.is_empty() {
        refused.untracked.push(untracked_line(source, files));
    } else if !unplaced(&found.tests, config, runner) {
        db.save_inventory(source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
    }
    Ok(())
}

fn fatal(refused: &mut Refused, current: &dyn Fn(&Row) -> String, db: &dyn Store, source: &str, error: String) -> Result<(), String> {
    let Some(message) = error.strip_prefix("4:") else {
        return refuse_failed(refused, current, db, source, error, true);
    };
    if cjin_runner::stop_requested() || cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end) {
        return Err(error);
    }
    refused.failed.push(source.to_owned());
    refused.faulted.push((source.to_owned(), message.to_owned()));
    Ok(())
}

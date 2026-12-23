mod diagnosis;
mod gone_tests;
mod missing_store;
mod pending_reason;
use diagnosis::diagnosis;
pub use missing_store::MissingStore;

use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_diff::diff_rows;
use cjin_rows::registration_key;
use cjin_rows::Row;
use cjin_rows::{ABSENT, WT};
use cjin_runner::{ListingError, Runner};
use cjin_store::Store;
#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub store: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String)>,
    pub tracer_faulted: Vec<String>,
}

pub fn discover_picked<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync),
    picked: &dyn Fn(&str) -> bool,
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    let missing = MissingStore::new(db);
    let db: &(dyn Store + Sync) = &missing;
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let mut found_stored = std::collections::HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    'walk: for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let matching = found_stored.remove(&source).flatten();
            let (ids, excluded) = match matching {
                Some(inventory) => (inventory.tests, inventory.ignored),
                None => {
                    let found = match select(&runner.kind).list(runner, root) {
                        Ok(found) => found,
                        Err(ListingError::Fatal(error)) => {
                            if error.starts_with("4:") && (cjin_runner::stop_requested()
                                || cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end)) {
                                return Err(error);
                            }
                            refused.failed.push(source.clone());
                            if let Some(message) = error.strip_prefix("4:") {
                                refused.faulted.push((source.clone(), message.to_owned()));
                                continue;
                            }
                            refused.messages.push(format!("{source}: {}", error.trim_start_matches("3:")));
                            let cause = match error.strip_prefix("1:") {
                                Some(build) => match diagnosis(gone_files(current, db, &db.inventories_of(&source)?), build.to_owned()) {
                                    cause if cause.starts_with("1:") => cause,
                                    cause => format!("1:{cause}"),
                                },
                                None => error,
                            };
                            refused.fatal.get_or_insert_with(|| listing_cause(cause));
                            continue;
                        }
                        Err(stop @ ListingError::Pending { .. }) if stop.stopped() => {
                            let (ListingError::Pending { message, .. } | ListingError::Fatal(message)) = stop;
                            refused.failed.push(source.clone());
                            refused.messages.push(format!("{source}: {message}"));
                            refused.stopped = Some((source.clone(), message));
                            break 'walk;
                        }
                        Err(ListingError::Pending { message, tests: listed, tracer_fault: true }) => {
                            refused.messages.push(format!("{source}: {message}"));
                            refused.tracer_faulted.push(source);
                            tests.extend(unique_cases(&listed, runner));
                            continue;
                        }
                        Err(ListingError::Pending { message, mut tests, tracer_fault: false }) => {
                            refused.failed.push(source.clone());
                            let stored = db.inventories_of(&source)?;
                            let mut known = stored.clone();
                            for folder in enclosing(root) {
                                known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                            }
                            let reason = refused.pending_reason(&source, message, gone_files(current, db, &known), picked);
                            let gone = gone_tests::gone_tests(select(&runner.kind), runner, &stored, current)?;
                            tests.extend(stored.into_iter().flat_map(|inv| inv.tests).filter(|id| !gone.contains(id)));
                            refused.pending.extend(unique_cases(&tests, runner).map(|case| (case, vec![reason.clone()])));
                            continue;
                        }
                    };
                    db.save_inventory(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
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

fn unique_cases<'a>(ids: &'a [String], runner: &'a RunnerConfig) -> impl Iterator<Item = TestCase> + 'a {
    let mut seen = std::collections::BTreeSet::new();
    ids.iter().filter(move |id| seen.insert(*id)).filter_map(move |id| TestCase::parse(id, runner))
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    let text = cause.trim_start_matches("3:");
    if cjin_cases::ToolFault::from_text(text).is_some() {
        format!("4:{text}")
    } else {
        cjin_cases::ToolFault::internal().error(text)
    }
}

fn enclosing(root: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = root;
    while !at.is_empty() {
        at = at.rsplit_once('/').map_or("", |(up, _)| up);
        out.push(at.to_string());
    }
    out
}

fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory]) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(row) != ABSENT {
            continue;
        }
        for (test, _) in db.tests_for_paths(&row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.iter().any(|(_, seen)| seen == &line) {
                lines.push((test, line));
            }
        }
    }
    lines
}

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}

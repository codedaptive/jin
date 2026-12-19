mod answering;
mod failed_key;
mod failure_of;
mod missing_store;
pub use missing_store::MissingStore;

use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_rows::registration_key;
use cjin_rows::Row;
use cjin_rows::{ABSENT, WT};
use cjin_runner::{ListingError, Runner};
use cjin_store::Store;

const FAILED: &str = "failed\n";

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
}

pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync),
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
            let matching = answering::answering(db, &source, current, true)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let matching = found_stored.remove(&source).flatten();
            let (ids, excluded) = match matching {
                Some(inventory) => match failure_of::failure_of(&inventory) {
                    Some(message) => {
                        refuse_failed(&mut refused, current, db, &source, message.to_string())?;
                        continue;
                    }
                    None => (inventory.tests, inventory.ignored),
                },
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
                            let cause = gone_files(current, db, &db.inventories_of(&source)?, error);
                            refused.fatal.get_or_insert(cause);
                            continue;
                        }
                        Err(ListingError::Failed { message, reads }) => {
                            refuse_failed(&mut refused, current, db, &source, message.clone())?;
                            if !reads.is_empty() {
                                db.save_inventory(&source, &failed_key::failed_key(&reads, &message), &reads, &[], &[])?;
                            }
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
                            let reason = if let Some(finding) = diagnosis.strip_prefix("1:") {
                                refused.findings.push(finding.to_owned());
                                finding.to_owned()
                            } else {
                                let reason = format!("{source}: {diagnosis}");
                                refused.messages.push(reason.clone());
                                reason
                            };
                            tests.extend(stored.into_iter().flat_map(|inv| inv.tests));
                            let mut seen = std::collections::BTreeSet::new();
                            refused.pending.extend(tests.iter().filter(|id| seen.insert(*id))
                                .filter_map(|id| TestCase::parse(id, runner)).map(|case| (case, vec![reason.clone()])));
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

fn refuse_failed(refused: &mut Refused, current: &dyn Fn(&Row) -> String, db: &dyn Store, source: &str, message: String) -> Result<(), String> {
    refused.failed.push(source.to_string());
    refused.messages.push(format!("{source}: {}", message.trim_start_matches("3:")));
    let cause = gone_files(current, db, &db.inventories_of(source)?, message);
    refused.fatal.get_or_insert(cause);
    Ok(())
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

fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory], error: String) -> String {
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
        format!("1:{}\n{error}", lines.join("\n"))
    }
}

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    answering::answering(db, source, current, false)
}

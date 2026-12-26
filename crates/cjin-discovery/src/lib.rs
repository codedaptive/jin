mod bounded_listing;
#[cfg(test)]
mod bounded_listing_tests;
mod diagnosis;
mod earlier_of;
#[cfg(test)]
mod earlier_of_tests;
mod fresh_listing;
mod gone_files;
#[cfg(test)]
mod gone_files_tests;
mod gone_tests;
mod keep_fatal;
#[cfg(test)]
mod keep_fatal_tests;
mod listing_stop;
#[cfg(test)]
mod listing_stop_tests;
mod listing_why;
#[cfg(test)]
mod listing_why_tests;
mod met_before_stop;
#[cfg(test)]
mod met_before_stop_tests;
mod missing_store;
mod pending_reason;
mod record_stop;
#[cfg(test)]
mod record_stop_tests;
mod refuse_fatal;
#[cfg(test)]
mod refuse_fatal_tests;
mod refuse_listing;
#[cfg(test)]
mod refuse_listing_tests;
mod work_stopped_at;
pub use met_before_stop::met_before_stop;
pub use missing_store::MissingStore;
pub use work_stopped_at::work_stopped_at;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_diff::diff_rows;
use cjin_rows::{registration_key, Row};
use cjin_runner::{Runner, StopKind};
use cjin_store::Store;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub whole: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub fatal_source: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String, StopKind)>,
    pub stopped_at: Option<std::time::Instant>,
    pub tracer_faulted: Vec<String>,
    pub met_faults: Vec<cjin_runner::MetFault>,
}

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
                    let list = || match &root.failed {
                        Some(text) => Err(Box::new(cjin_runner::ListingError::Fatal(text.clone()))),
                        None => select(&runner.kind).list(runner, &root.path).map_err(Box::new),
                    };
                    let found = match fresh_listing::fresh_listing(&mut refused, &source, list) {
                        None => break 'walk,
                        Some(Ok(found)) => found,
                        Some(Err(error)) => {
                            tests.extend(refused.refuse_listing(*error, runner, &root.path, select(&runner.kind),
                                db, current, picked)?);
                            continue;
                        }
                    };
                    db.save_inventory_needing(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored, None)?;
                    relisted.push(source);
                    (found.tests, found.ignored)
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

fn listing_text(text: &str) -> &str {
    text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)
}

pub fn matching_inventory(
    db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}

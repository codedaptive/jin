mod bounded_listing;
#[cfg(test)]
mod bounded_listing_tests;
mod diagnosis;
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
mod unlisted_at_bound;
#[cfg(test)]
mod unlisted_at_bound_tests;
mod unreached_roots;
#[cfg(test)]
mod unreached_roots_tests;
pub use missing_store::MissingStore;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_diff::diff_rows;
use cjin_rows::{registration_key, Row};
use cjin_runner::{Discovery, ListingError, Runner};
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
    pub visited: Vec<String>,
    pub stopped: Option<(String, String)>,
    pub tracer_faulted: Vec<String>,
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
    let mut held = Vec::new();
    'walk: for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let (ids, excluded) = match found_stored.remove(&source).flatten() {
                Some(inventory) => {
                    db.hold_answered(&[], &[], &[(source, inventory.key)])?;
                    (inventory.tests, inventory.ignored)
                }
                None => {
                    let unlisted = || std::iter::once(source.clone())
                        .chain(unreached_roots::unreached_roots(configs, &found_stored)).collect();
                    let list = || select(&runner.kind).list(runner, root);
                    let found = match fresh_listing(&mut refused, &source, unlisted, list) {
                        None => break 'walk,
                        Some(Ok(found)) => found,
                        Some(Err(error)) => {
                            tests.extend(refused.refuse_listing(error, runner, root, select(&runner.kind),
                                db, current, picked, &mut held)?.into_iter().flatten());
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

fn fresh_listing(
    refused: &mut Refused, source: &str, unlisted: impl FnOnce() -> Vec<String>,
    list: impl FnOnce() -> Result<Discovery, ListingError>,
) -> Option<Result<Discovery, ListingError>> {
    let told = cjin_runner::stop_requested();
    if told || past_bound() {
        let stop = if told { cjin_runner::told_to_stop(&format!("{source} listing")) }
            else { unlisted_at_bound::unlisted_at_bound(&unlisted()) };
        refused.record_stop(source.to_owned(), stop, None);
        return None;
    }
    let listing = list();
    let error = match &listing {
        Err(ListingError::Fatal(m)) if m.starts_with("4:") => return Some(listing),
        Err(ListingError::Fatal(message) | ListingError::Pending { message, .. }) => Some(message.as_str()),
        Ok(_) => None,
    };
    let bound = error.filter(|m| cjin_runner::at_bound(m));
    let roots = bound.map_or_else(Vec::new, |_| unlisted());
    if let Some(stop) = listing_stop::listing_stop(source, error, cjin_runner::stop_requested(), &roots) {
        refused.record_stop(source.to_owned(), stop, bound);
        return None;
    }
    Some(listing)
}

fn past_bound() -> bool {
    cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end)
}

fn listing_text(text: &str) -> &str {
    text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)
}

pub fn matching_inventory(
    db: &dyn Store, source: &str, current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}

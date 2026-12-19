use crate::classify_listing::classify_listing;
use crate::enclosing::enclosing;
use crate::gone_files::gone_files;
use crate::prepare_inventories::prepare_inventories;
use crate::{MissingStore, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{registration_key, Row};
use cjin_runner::{ListingError, Runner};
use cjin_store::Store;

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
    let mut found_stored = prepare_inventories(configs, prebuild, current, db)?;
    'walk: for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let matching = found_stored.remove(&source).flatten();
            let (ids, excluded) = match matching {
                Some(inventory) => (inventory.tests, inventory.ignored),
                None => match select(&runner.kind).list(runner, root).map_err(classify_listing) {
                    Ok(found) => {
                        db.save_inventory(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
                        relisted.push(source);
                        (found.tests, found.ignored)
                    }
                    Err(ListingError::Fatal(error)) => {
                        refused.record_fatal(source, error, current, db)?;
                        continue;
                    }
                    Err(ListingError::Pending { message, .. }) if cjin_runner::ended_by_stop(&message) => {
                        refused.record_stop(source, message);
                        break 'walk;
                    }
                    Err(ListingError::Pending { message, tracer_fault: true, tests }) => {
                        refused.record_tracer_fault(source, message);
                        (tests, Vec::new())
                    }
                    Err(ListingError::Pending { message, mut tests, .. }) => {
                        if cjin_runner::at_bound(&message) {
                            refused.bounded.push(source.clone());
                        } else {
                            refused.failed.push(source.clone());
                        }
                        let stored = db.inventories_of(&source)?;
                        let mut known = stored.clone();
                        for folder in enclosing(root) {
                            known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                        }
                        let reason = refused.pending_reason(&source, message, gone_files(current, db, &known), picked);
                        tests.extend(stored.into_iter().flat_map(|inv| inv.tests));
                        let mut seen = std::collections::BTreeSet::new();
                        refused.pending.extend(tests.iter().filter(|id| seen.insert(*id))
                            .filter_map(|id| TestCase::parse(id, runner)).map(|case| (case, vec![reason.clone()])));
                        continue;
                    }
                },
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    refused.store = missing.said();
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

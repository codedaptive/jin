use crate::diagnosis::diagnosis;
use crate::gone_files::gone_files;
use crate::{matching_inventory, MissingStore, Refused};
use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_rows::registration_key;
use cjin_rows::Row;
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
                    match select(&runner.kind).list(runner, root) {
                        Ok(found) => {
                            db.save_inventory(&source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
                            relisted.push(source);
                            (found.tests, found.ignored)
                        }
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
                            refused.messages.push(format!("{source}: {error}"));
                            let lines = gone_files(current, db, &db.inventories_of(&source)?);
                            refused.fatal.get_or_insert_with(|| listing_cause(diagnosis(lines, error)));
                            continue;
                        }
                        Err(stop @ ListingError::Pending { .. }) if stop.stopped() => {
                            let (ListingError::Pending { message, .. } | ListingError::Fatal(message)) = stop;
                            refused.failed.push(source.clone());
                            refused.messages.push(format!("{source}: {message}"));
                            refused.stopped = Some((source.clone(), message));
                            break 'walk;
                        }
                        Err(ListingError::Pending { message, tracer_fault: true, tests }) => {
                            let line = format!("{source}: {message}");
                            refused.tracer_faulted.push(source);
                            if !refused.messages.contains(&line) {
                                refused.messages.push(line);
                            }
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
                    }
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    refused.store = missing.said();
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    if cjin_cases::ToolFault::from_text(&cause).is_some() {
        format!("4:{cause}")
    } else {
        cjin_cases::ToolFault::internal().error(&cause)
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

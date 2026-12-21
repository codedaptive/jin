use crate::{gone_files::gone_files, gone_tests, keep_fatal::keep_fatal, listing_end::listing_end, listing_stop::listing_stop, matching_inventory};
use crate::{unlisted_at_bound::unlisted_at_bound, unreached_roots::unreached_roots, MissingStore, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{registration_key, Row};
use cjin_runner::{ListingError, Runner};
use cjin_store::{Store, StoredInventory};

pub fn discover_all<'a>(
    configs: &[RunnerConfig], listings: &std::collections::BTreeMap<String, String>,
    select: &dyn Fn(&str) -> &'a dyn Runner, prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String, unbounded: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync), build: std::time::Duration,
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    let missing = MissingStore::new(db);
    let db: &(dyn Store + Sync) = &missing;
    let (mut refused, mut tests, mut relisted) = (Refused::default(), Vec::new(), Vec::new());
    let mut ignored = std::collections::BTreeSet::new();
    let (mut found_stored, mut to_build) = (std::collections::HashMap::new(), Vec::new());
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let matching = matching_inventory(db, &source, current)?.filter(|inv| inv.needs_features.is_some());
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    let past_bound = || cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end);
    let (mut held, mut listing_ends) = (Vec::new(), std::collections::BTreeMap::new());
    'walk: for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            refused.visited.push(source.clone());
            let (ids, excluded) = match found_stored.remove(&source).flatten() {
                Some(StoredInventory { tests, ignored, needs_features: Some(map), .. }) => {
                    refused.needs_features_folders.extend(map);
                    (tests, ignored)
                }
                _ => {
                    let unlisted = || std::iter::once(source.clone())
                        .chain(unreached_roots(configs, &found_stored)).collect::<Vec<_>>();
                    let told = cjin_runner::stop_requested();
                    if told || past_bound() {
                        let stop = if told { cjin_runner::told_to_stop(&format!("{source} listing")) }
                            else { unlisted_at_bound(&unlisted()) };
                        record_stop(&mut refused, source, stop, None);
                        break 'walk;
                    }
                    let listing_name = listings.get(&source).unwrap_or(&source);
                    let _end = match listing_end(&mut listing_ends, listing_name, build, cjin_runner::deadline(), std::time::Instant::now()) {
                        Ok(end) => end,
                        Err(message) => {
                            refused.failed.push(source.clone());
                            refused.faulted.push((source, message));
                            continue;
                        }
                    };
                    let listing = select(&runner.kind).list(runner, root);
                    let error = listing.as_ref().err().map(
                        |(ListingError::Pending { message, .. } | ListingError::Fatal(message))| message.as_str());
                    let bound = error.filter(|m| cjin_runner::at_bound(m));
                    if let Some(stop) = listing_stop(&source, error, cjin_runner::stop_requested(), &bound.map_or_else(Vec::new, |_| unlisted())) {
                        record_stop(&mut refused, source, stop, bound);
                        break 'walk;
                    }
                    let found = match listing {
                        Ok(found) => found,
                        Err(ListingError::Fatal(error)) => {
                            refused.failed.push(source.clone());
                            if let Some(message) = error.strip_prefix("4:") {
                                refused.faulted.push((source.clone(), message.to_owned()));
                                continue;
                            }
                            let message = format!("{source}: {}", error.trim_start_matches("3:"));
                            let cause = match error.strip_prefix("1:") {
                                Some(build) => match gone_files(unbounded, db, &db.inventories_of(&source)?, build.to_owned()) {
                                    cause if cause.starts_with("1:") => cause,
                                    cause => format!("1:{cause}"),
                                },
                                None => error,
                            };
                            keep_fatal(&mut refused, &mut held, source, message, cause);
                            continue;
                        }
                        Err(ListingError::Pending { message, mut tests, tracer_fault }) => {
                            let actionable = !tracer_fault;
                            let fault = message.strip_prefix("4:").filter(|_| actionable);
                            refused.failed.push(source.clone());
                            let stored = db.inventories_of(&source)?;
                            let mut known = stored.clone();
                            for folder in enclosing(root) {
                                known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                            }
                            let diagnosis = gone_files(unbounded, db, &known, fault.unwrap_or(&message).to_owned());
                            if let Some(detail) = fault {
                                refused.faulted.push((source.clone(), detail.to_owned()));
                            } else if actionable {
                                refused.broken.push((source.clone(), diagnosis.clone()));
                            } else {
                                refused.traced.push((source.clone(), diagnosis.clone()));
                            }
                            let reason = if let Some(finding) = diagnosis.strip_prefix("1:") {
                                refused.findings.push(finding.to_owned());
                                finding.to_owned()
                            } else {
                                let reason = format!("{source}: {diagnosis}");
                                if fault.is_none() {
                                    refused.messages.push(reason.clone());
                                }
                                reason
                            };
                            let gone = gone_tests::gone_tests(select(&runner.kind), runner, &stored, unbounded)?;
                            tests.extend(stored.into_iter().flat_map(|inv| inv.tests).filter(|id| !gone.contains(id)));
                            let mut seen = std::collections::BTreeSet::new();
                            refused.pending.extend(tests.iter().filter(|id| seen.insert(*id))
                                .filter_map(|id| TestCase::parse(id, runner)).map(|case| (case, vec![reason.clone()])));
                            continue;
                        }
                    };
                    db.save_inventory_needing(&source, &registration_key(&found.rows), &found.rows,
                        &found.tests, &found.ignored, Some(&found.needs_features_folders))?;
                    refused.needs_features_folders.extend(found.needs_features_folders);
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

fn record_stop(refused: &mut Refused, source: String, message: String, root_message: Option<&str>) {
    refused.failed.push(source.clone());
    refused.messages.push(format!("{source}: {}", root_message.unwrap_or(&message)));
    refused.stopped = Some((source, message));
}

fn enclosing(root: &str) -> Vec<String> {
    let (mut out, mut at) = (Vec::new(), root);
    while !at.is_empty() {
        at = at.rsplit_once('/').map_or("", |(up, _)| up);
        out.push(at.to_string());
    }
    out
}

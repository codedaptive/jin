use crate::listing_result::ListingResult;
use crate::unplaced::unplaced;
use crate::{answers, untracked::untracked, enclosing::enclosing, gone_files::gone_files, matching_inventory, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{registration_key, Row};
use cjin_runner::{Discovery, ListingError, Runner};
use cjin_store::{Store, StoredInventory};
use std::collections::{BTreeSet, HashMap};

pub fn discover_listed<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
    db: &dyn Store,
) -> ListingResult {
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
                Some(inventory) => (inventory.tests, inventory.ignored),
                None => {
                    let backend = select(&runner.kind);
                    let found = match backend.list(runner, root) {
                        Ok(found) => found,
                        Err(ListingError::Fatal(error)) => {
                            if error.starts_with("4:") { return Err(error); }
                            refused.failed.push(source.clone());
                            refused.messages.push(format!("{source}: {}", error.trim_start_matches("3:")));
                            let cause = gone_files(current, db, &db.inventories_of(&source)?, error);
                            refused.fatal.get_or_insert(cause);
                            continue;
                        }
                        Err(ListingError::Pending { message, tracer_fault, mut tests }) => {
                            refused.failed.push(source.clone());
                            let stored = db.inventories_of(&source)?;
                            let mut known = stored.clone();
                            for folder in enclosing(root) {
                                known.extend(db.inventories_of(&format!("{}:{folder}", runner.name))?);
                            }
                            let diagnosis = gone_files(current, db, &known, message);
                            tests.extend(stored.into_iter().filter(|inv| answers(inv, current, tracked)).flat_map(|inv| inv.tests));
                            pending(&mut refused, runner, &source, diagnosis, tracer_fault, tests);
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
    let finding = (!ignored.is_empty()).then(|| {
        format!("{} tests are marked ignored and never run: {}", ignored.len(), ignored.into_iter().collect::<Vec<_>>().join(", "))
    });
    Ok((tests, relisted, finding, refused))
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
            let matching = matching_inventory(db, &source, current, tracked)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    Ok(found_stored)
}

fn pending(refused: &mut Refused, runner: &RunnerConfig, source: &str, diagnosis: String, tracer_fault: bool, tests: Vec<String>) {
    let reason = if let Some(finding) = diagnosis.strip_prefix("1:") {
        refused.findings.push(finding.to_owned());
        finding.to_owned()
    } else {
        let reason = format!("{source}: {diagnosis}");
        refused.messages.push(reason.clone());
        refused.tracer_fault |= tracer_fault;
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
        refused.untracked.push(format!(
            "{source}: its listing read {}, which git does not track; it is used for this call and not kept. Track it, or declare it as outside in jin.toml.",
            files.into_iter().collect::<Vec<_>>().join(", ")
        ));
    } else if !unplaced(&found.tests, config, runner) {
        db.save_inventory(source, &registration_key(&found.rows), &found.rows, &found.tests, &found.ignored)?;
    }
    Ok(())
}

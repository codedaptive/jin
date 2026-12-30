use crate::list_fresh::list_fresh;
use crate::stored_listings::stored_listings;
use crate::uncollected_look::UncollectedLook;
use crate::{MissingStore, Refused};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::Runner;
use cjin_store::History;

pub fn discover_picked<'a>(
    configs: &[RunnerConfig], runners: &[RunnerConfig], select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]), current: &dyn Fn(&Row) -> String,
    db: &MissingStore<'_>, picked: &dyn Fn(&str) -> bool,
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    let mut refused = Refused::default();
    let mut tests = Vec::new();
    let mut ignored = std::collections::BTreeSet::new();
    let mut relisted = Vec::new();
    let (mut found_stored, to_build) = stored_listings(configs, current, db)?;
    prebuild(&to_build);
    'walk: for runner in configs {
        let configured = runners.iter().find(|full| full.name == runner.name)
            .ok_or_else(|| format!("runner {} is not in the configuration", runner.name))?;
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
                            runner, configured, &root.path, select(&runner.kind), db, current, picked,
                        )?);
                        continue;
                    }
                    (inventory.tests, inventory.ignored)
                }
                None => {
                    let look = UncollectedLook {
                        root: &root.path, runner, configured, source: &source, db, current, picked,
                    };
                    let tool = select(&runner.kind);
                    let listed = list_fresh(
                        &look, root.failed.as_deref(), tool, &mut refused, &mut tests, &mut relisted, &cjin_runner::launch_refused,
                    )?;
                    let Some(listed) = listed else { break 'walk };
                    listed
                }
            };
            ignored.extend(excluded);
            tests.extend(ids.iter().filter_map(|id| TestCase::parse(id, runner)));
        }
    }
    Ok((tests, relisted, ignored.into_iter().collect(), refused))
}

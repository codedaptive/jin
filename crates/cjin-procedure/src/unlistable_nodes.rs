use crate::listing_failed::listing_failed;
use cjin_cases::RunnerConfig;
use cjin_rows::Row;
use cjin_store::Store;
use std::collections::{BTreeMap, BTreeSet};

#[allow(clippy::too_many_arguments)]
pub(crate) fn unlistable_nodes<'a>(
    store: &dyn Store, current: &dyn Fn(&Row) -> String, configured: &[RunnerConfig], runners: &[RunnerConfig],
    nodes: impl IntoIterator<Item = &'a str>, overlaps: &dyn Fn(&str, &str) -> bool,
    parts: &dyn Fn(&str, &RunnerConfig, &str) -> Vec<String>, skipped: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
    let mut failed = BTreeMap::new();
    for id in nodes {
        for runner in runners {
            for root in runner.roots.iter().filter(|root| overlaps(id, &root.path)) {
                for part in parts(id, runner, &root.path) {
                    let target = cjin_cases::source_key(&runner.name, &part);
                    let Some(why) = listing_failed(store, current, configured, &target, skipped)? else { continue };
                    let source = cjin_cases::source_key(&runner.name, &root.path);
                    failed.entry(id.to_owned()).or_insert_with(Vec::new).push((source, why));
                    break;
                }
            }
        }
    }
    Ok(failed)
}

use crate::listing_failed::listing_failed;
use cjin_cases::RunnerConfig;
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::{BTreeMap, BTreeSet};

#[allow(clippy::too_many_arguments)]
pub(crate) fn unlistable_nodes<'a>(
    store: &dyn Store, states: &FileStates, left_out: &BTreeSet<String>, folders: &BTreeSet<String>,
    runners: &[RunnerConfig], nodes: impl IntoIterator<Item = &'a str>,
    overlaps: &dyn Fn(&str, &str) -> bool, skipped: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
    let mut failed = BTreeMap::new();
    for id in nodes {
        for runner in runners {
            for root in runner.roots.iter().filter(|root| overlaps(id, &root.path)) {
                let source = format!("{}:{}", runner.name, root.path);
                if let Some(why) = listing_failed(store, states, left_out, folders, &source, skipped)? {
                    failed.entry(id.to_owned()).or_insert_with(Vec::new).push((source, why));
                }
            }
        }
    }
    Ok(failed)
}

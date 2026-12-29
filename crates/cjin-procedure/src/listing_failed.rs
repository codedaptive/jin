use crate::kept_failure::kept_failure;
use crate::kept_listings::kept_listings;
use cjin_cases::{bound_message, own_root, RunnerConfig};
use cjin_rows::Row;
use cjin_store::Store;
use std::collections::BTreeSet;

pub(crate) fn listing_failed(
    store: &dyn Store, current: &dyn Fn(&Row) -> String, runners: &[RunnerConfig], source: &str, skipped: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    let root = own_root(runners, source);
    if skipped.contains(source) || skipped.contains(&root) {
        return Ok(None);
    }
    Ok(kept_failure(store, &kept_listings(store)?, current, runners, source, Some(&root), skipped)?
        .as_deref().map(bound_message))
}

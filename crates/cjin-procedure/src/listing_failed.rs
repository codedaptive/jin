use crate::kept_listings::kept_listings;
use crate::own_root::own_root;
use crate::path_of::path_of;
use cjin_cases::{path_within, RunnerConfig};
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn listing_failed(
    store: &dyn Store, states: &FileStates, runners: &[RunnerConfig], source: &str, skipped: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    let root = own_root(runners, source);
    if skipped.contains(source) || skipped.contains(&root) {
        return Ok(None);
    }
    let mut notes = kept_listings(store)?;
    notes.retain(|(at, _, _)| own_root(runners, at) == root);
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, (at, _, _)) in notes.iter().enumerate() {
        last.insert(at, n);
    }
    for (at, n) in last.into_iter().filter(|(at, _)| path_within(path_of(source), path_of(at))) {
        let (_, code, why) = &notes[n];
        let now = states.code_hash(&[path_of(at).to_string()]);
        if skipped.contains(at) || why.is_empty() || cjin_rows::never_equal(&now) || code != &now {
            continue;
        }
        let cleared = notes[n + 1..].iter().any(|(other, _, why)| why.is_empty() && path_within(path_of(other), path_of(at)));
        if !cleared {
            return Ok(Some(cjin_cases::bound_message(why)));
        }
    }
    Ok(None)
}

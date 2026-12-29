use crate::kept_listings::kept_listings;
use crate::path_of::path_of;
use cjin_cases::{own_root, path_within, RunnerConfig};
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn listing_failed(
    store: &dyn Store, states: &FileStates, runners: &[RunnerConfig], source: &str, skipped: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    let Some(target) = path_of(source) else { return Ok(None) };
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
    Ok(last.iter().find_map(|(&at, &n)| {
        let path = path_of(at).filter(|path| path_within(target, path))?;
        let (_, code, why) = &notes[n];
        if skipped.contains(at) || why.is_empty() {
            return None;
        }
        let now = states.code_hash(&[path.to_owned()]);
        if cjin_rows::never_equal(&now) || code != &now {
            return None;
        }
        let cleared = notes[n + 1..].iter().any(|(other, _, why)| {
            why.is_empty() && path_of(other).is_some_and(|folder| path_within(folder, path))
        });
        (!cleared).then(|| cjin_cases::bound_message(why))
    }))
}

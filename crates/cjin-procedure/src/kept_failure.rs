use crate::kept_listings::KeptListing;
use crate::notes_for::notes_for;
use crate::path_of::path_of;
use cjin_cases::{own_root, path_within, source_key, RunnerConfig};
use cjin_rows::Row;
use cjin_store::Store;
use std::collections::BTreeSet;

pub(crate) fn kept_failure(
    store: &dyn Store, notes: &[KeptListing], current: &dyn Fn(&Row) -> String, runners: &[RunnerConfig],
    source: &str, root: Option<&str>, skipped: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    let Some(target) = path_of(source) else { return Ok(None) };
    let owners = match root {
        Some(own) => vec![own.to_owned()],
        None => runners.iter().filter(|runner| source.split_once(':').is_some_and(|(name, _)| runner.name == name))
            .flat_map(|runner| runner.roots.iter().filter(|root| path_within(&root.path, target))
                .map(move |root| source_key(&runner.name, &root.path))).collect(),
    };
    let descendants: BTreeSet<_> = notes.iter().map(|note| note.source.as_str())
        .filter(|at| path_of(at).is_some_and(|path| path_within(target, path))).collect();
    for owner in owners {
        let sources = descendants.iter().copied().filter(|at| own_root(runners, at) == owner && *at != owner);
        let direct = (root.is_none() || descendants.contains(owner.as_str())).then_some(owner.as_str());
        for at in direct.into_iter().chain(sources).filter(|at| !skipped.contains(*at)) {
            if let Some(why) = newest_failure(store, notes, current, at)? {
                return Ok(Some(why.strip_prefix("1:").unwrap_or(&why).to_owned()));
            }
        }
    }
    Ok(None)
}

fn newest_failure(
    store: &dyn Store, notes: &[KeptListing], current: &dyn Fn(&Row) -> String, source: &str,
) -> Result<Option<String>, String> {
    let inventories = store.inventories_of(source).map_err(|error| format!("4:{error}"))?;
    let newest = inventories.into_iter().filter(|inv| inv.failure.is_some() && !inv.rows.is_empty())
        .filter(|inv| cjin_diff::diff_rows(&inv.rows, current).is_empty())
        .min_by_key(|inv| notes_for(notes, source).position(|note| note.key.as_ref() == Some(&inv.key)).unwrap_or(usize::MAX));
    Ok(newest.and_then(|inv| inv.failure))
}

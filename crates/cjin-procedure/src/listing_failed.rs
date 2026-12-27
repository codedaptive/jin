use crate::left_out_root::left_out_root;
use crate::listing::LISTING;
use crate::path_of::path_of;
use cjin_cases::path_within;
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn listing_failed(
    store: &dyn Store, states: &FileStates, left_out: &BTreeSet<String>, folders: &BTreeSet<String>, source: &str,
    skipped: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    if skipped.contains(source) {
        return Ok(None);
    }
    let (runner, path) = source.split_once(':').unwrap_or(("", source));
    let rows = store.findings().map_err(|e| format!("4:{e}"))?;
    let notes: Vec<(&str, &str, &str)> = rows.iter().filter(|(kind, _)| kind == LISTING).filter_map(|(_, m)| {
        let mut parts = m.splitn(3, '\t');
        Some((parts.next()?, parts.next()?, parts.next()?))
    }).filter(|(at, code, _)| !cjin_rows::never_equal(code) && at.split_once(':').is_some_and(|(r, p)| {
        r == runner && (path_within(p, path) || (path_within(path, p) && !left_out_root(p, left_out, folders)))
    })).collect();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, (at, _, _)) in notes.iter().enumerate() {
        last.insert(at, n);
    }
    for (at, n) in last {
        let (_, code, why) = notes[n];
        let now = states.code_hash(&[path_of(at).to_string()]);
        if skipped.contains(at) || why.is_empty() || cjin_rows::never_equal(&now) || code != now {
            continue;
        }
        let cleared = notes[n + 1..].iter().any(|(other, _, why)| why.is_empty() && path_within(path_of(other), path_of(at)));
        if !cleared {
            return Ok(Some(cjin_cases::bound_message(why)));
        }
    }
    Ok(None)
}

use crate::left_out_root::left_out_root;
use crate::listing::LISTING;
use crate::path_of::path_of;
use crate::scope::Scope;
use cjin_cases::path_within;
use cjin_store::Store;
use std::collections::BTreeMap;

pub(crate) fn listing_failed(store: &dyn Store, scope: &Scope, source: &str) -> Result<Option<String>, String> {
    let (runner, path) = source.split_once(':').unwrap_or(("", source));
    let rows = store.findings().map_err(|e| format!("4:{e}"))?;
    let notes: Vec<(&str, &str, &str)> = rows.iter().filter(|(kind, _)| kind == LISTING).filter_map(|(_, m)| {
        let mut parts = m.splitn(3, '\t');
        Some((parts.next()?, parts.next()?, parts.next()?))
    }).filter(|(at, _, _)| at.split_once(':').is_some_and(|(r, p)| {
        r == runner && (path_within(p, path) || path_within(path, p) && !left_out_root(p, &scope.left_out, &scope.left_out_folders))
    })).collect();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, (at, _, _)) in notes.iter().enumerate() {
        last.insert(at, n);
    }
    for (at, n) in last {
        let (_, code, why) = notes[n];
        if why.is_empty() || code != scope.states.code_hash(&[path_of(at).to_string()]) {
            continue;
        }
        let cleared = notes[n + 1..].iter().any(|(other, _, why)| why.is_empty() && path_within(path_of(other), path_of(at)));
        if !cleared {
            return Ok(Some(why.to_string()));
        }
    }
    Ok(None)
}

//! What the last listing of each runner target said (ruling 78): kept per target, so a later listing of one target
//! never clears another's failure, and kept by `cjin init` too, so a plan right after a failed `init` refuses.
use cjin_cases::path_within;
use cjin_repo::FileStates;
use cjin_store::Store;
use std::collections::BTreeMap;

/// The kind of the stored note on a runner target's last listing.
pub const LISTING: &str = "listing";

/// Keeps, for the runner target `source` (`runner:path`), whether its tests could be listed for the files it holds
/// now (`states`): `why` when not, nothing when they could, which clears an earlier failure of that target and of the
/// targets inside it.
pub fn remember_listing(store: &dyn Store, states: &FileStates, source: &str, why: Option<&str>) -> Result<(), String> {
    let code = states.code_hash(&[path_of(source).to_string()]);
    let message = format!("{source}\t{code}\t{}", why.unwrap_or_default().replace(['\t', '\n'], " "));
    store.save_feedback(LISTING, &[source.to_string()], &message).map_err(|e| format!("4:{e}"))
}

/// The cause a stored listing of a target sharing files with `source` (`runner:path`: the one inside it, or one
/// holding it) failed with, when that target's files are those it failed for and no later listing of it, or of a
/// target holding it, could list its tests.
pub(crate) fn listing_failed(store: &dyn Store, states: &FileStates, source: &str) -> Result<Option<String>, String> {
    let (runner, path) = source.split_once(':').unwrap_or(("", source));
    let rows = store.findings().map_err(|e| format!("4:{e}"))?;
    let notes: Vec<(&str, &str, &str)> = rows.iter().filter(|(kind, _)| kind == LISTING).filter_map(|(_, m)| {
        let mut parts = m.splitn(3, '\t');
        Some((parts.next()?, parts.next()?, parts.next()?))
    }).filter(|(at, _, _)| at.split_once(':').is_some_and(|(r, p)| r == runner && (path_within(p, path) || path_within(path, p)))).collect();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, (at, _, _)) in notes.iter().enumerate() {
        last.insert(at, n);
    }
    for (at, n) in last {
        let (_, code, why) = notes[n];
        if why.is_empty() || code != states.code_hash(&[path_of(at).to_string()]) {
            continue;
        }
        let cleared = notes[n + 1..].iter().any(|(other, _, why)| why.is_empty() && path_within(path_of(other), path_of(at)));
        if !cleared {
            return Ok(Some(why.to_string()));
        }
    }
    Ok(None)
}

/// The path of a `runner:path` source.
fn path_of(source: &str) -> &str {
    source.split_once(':').map_or(source, |(_, p)| p)
}

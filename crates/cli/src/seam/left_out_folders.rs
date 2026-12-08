//! left_out_folders: the left-out paths of `ccjin run`'s and `ccjin learn`'s refusal with every wholly left-out folder
//! but `validation` named once, as the folder, the way spec s8:282 names a folder rather than each file in it.
use std::collections::{BTreeMap, BTreeSet};

/// `taken`, every left-out path a selected check takes in with the ids taking it in, with each folder all of whose
/// paths in `tracked` (as `index_paths` gives them: git's index for the checked-out paths, then every path not checked
/// out; any order, repeats allowed) are in `taken` named once as the folder, without a trailing slash. A checked-out
/// path `tracked` lacks is not counted, so it can make a folder named whole, which changes the name in the refusal and
/// its fix line, never which paths are refused. The topmost such folder is named; the repository root never is, nor
/// `validation`, so a missing `validation/jin/` (which spec s7:228 requires in every folder a check runs in) is named
/// `validation/jin`. A folder's ids are the sorted union of its paths' ids, each once. A path under no named folder
/// stays as it is. The result is sorted by name, each name once.
pub(crate) fn left_out_folders(taken: Vec<(String, Vec<String>)>, tracked: &[String]) -> Vec<(String, Vec<String>)> {
    let tracked: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    let tracked_under = count_by_folder(tracked.iter().copied());
    let taken_under = count_by_folder(taken.iter().filter_map(|(path, _)| tracked.get(path.as_str()).copied()));
    let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (path, ids) in taken {
        let folder = folders(&path)
            .find(|folder| {
                *folder != "validation"
                    && tracked_under.get(folder).is_some_and(|count| taken_under.get(folder) == Some(count))
            })
            .map(str::to_string);
        named.entry(folder.unwrap_or(path)).or_default().extend(ids);
    }
    named.into_iter().map(|(name, ids)| (name, ids.into_iter().collect())).collect()
}

/// How many of `paths` lie under each folder, at any depth.
fn count_by_folder<'a>(paths: impl Iterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for path in paths {
        for folder in folders(path) {
            *counts.entry(folder).or_insert(0) += 1;
        }
    }
    counts
}

/// Every folder holding `path`, topmost first, the root left out: `a/b/x` gives `a`, then `a/b`. Cutting at a `/`
/// keeps `ab/x` out of `a`.
fn folders(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(move |(at, _)| &path[..at])
}

//! `listed_paths`: the tracked and untracked paths of a repository as one sorted list of text.

use std::path::PathBuf;

/// Every path in `tracked` as text, plus every path in `untracked`, sorted, each once: a path in both lists, or
/// listed twice in one, is kept once. A tracked path that is not UTF-8 is an error naming it.
pub(crate) fn listed_paths(tracked: &[PathBuf], untracked: Vec<String>) -> Result<Vec<String>, String> {
    let mut paths = tracked
        .iter()
        .map(|path| {
            path.to_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("the path {} is not UTF-8", path.to_string_lossy()))
        })
        .collect::<Result<Vec<String>, String>>()?;
    paths.extend(untracked);
    paths.sort();
    paths.dedup();
    Ok(paths)
}

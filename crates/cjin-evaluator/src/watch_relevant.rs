use super::super::set_aside::set_aside;
use read_regular::PathShape;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn relevant(top: &Path, path: &Path, tracked: Option<&BTreeSet<String>>, include_cache_dir: bool) -> Option<String> {
    let rel = path.strip_prefix(top).ok()?.to_string_lossy().replace('\\', "/");
    if rel.is_empty() {
        return None;
    }
    let empty = BTreeSet::new();
    let files = tracked.unwrap_or(&empty);
    let mut start = 0;
    for part in rel.split('/') {
        let end = start + part.len();
        let last = end == rel.len();
        if last && include_cache_dir && part == cjin_tree::BYTECODE_CACHE {
            break;
        }
        let folder = !last || read_regular::shape(path) == PathShape::Directory;
        if cjin_tree::passed_over(
            &rel[..end], folder, |_| false, |r| set_aside(r, files),
            |r| crate::has_tracked::has_tracked(r, files),
        ) {
            return None;
        }
        start = end + 1;
    }
    Some(rel)
}

#[cfg(test)]
#[path = "watch_relevant_tests.rs"]
mod watch_relevant_tests;

//! `parse_porcelain_status`: `git status --porcelain=v2 -z` output as changed paths below a prefix.

use std::collections::HashSet;

/// The paths of each entry (modified, staged, deleted, renamed from and to, unmerged, untracked), in git's order
/// without repeats, made relative to `prefix` (git's `--show-prefix` for the folder asked about); a path outside
/// `prefix`, or equal to it, is left out. Type `1` has its path in the 9th field, `u` in the 11th, `?` from byte 2,
/// and `2` (a rename or copy) in the 10th, with the path it came from as the next entry, listed first.
pub(crate) fn parse_porcelain_status(status: &str, prefix: &str) -> Vec<String> {
    let (mut paths, mut seen) = (Vec::new(), HashSet::new());
    let mut entries = status.split('\0');
    while let Some(entry) = entries.next() {
        let path = match entry.as_bytes().first() {
            Some(b'1') => entry.splitn(9, ' ').nth(8),
            Some(b'u') => entry.splitn(11, ' ').nth(10),
            Some(b'?') => entry.get(2..),
            Some(b'2') => {
                let to = entry.splitn(10, ' ').nth(9);
                if let Some(from) = entries.next() {
                    push(&mut paths, &mut seen, prefix, from);
                }
                to
            }
            _ => None,
        };
        if let Some(path) = path {
            push(&mut paths, &mut seen, prefix, path);
        }
    }
    paths
}

/// Adds `path` made relative to `prefix`, once; a path outside `prefix` or empty is left out.
fn push(paths: &mut Vec<String>, seen: &mut HashSet<String>, prefix: &str, path: &str) {
    match path.strip_prefix(prefix) {
        Some(rel) if !rel.is_empty() && seen.insert(rel.to_string()) => paths.push(rel.to_string()),
        _ => {}
    }
}

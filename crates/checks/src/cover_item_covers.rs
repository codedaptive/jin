//! Says whether one item of a `covers` list covers a repository-relative path.

use crate::glob_matches::glob_matches;
use crate::is_cover_glob::is_cover_glob;

/// True when the cover item `item` covers `path`. Both are repository-relative, so a glob is anchored at the
/// repository's top. A glob covers a path when it matches the path or one of the folders above it; any other item
/// covers itself and everything under it, and `""` or `"."` is the whole repository.
pub fn cover_item_covers(item: &str, path: &str) -> bool {
    if is_cover_glob(item) {
        return folder_prefixes(path).any(|prefix| glob_matches(item, prefix));
    }
    item.is_empty()
        || item == "."
        || path.strip_prefix(item).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The path cut after each of its components: `a`, `a/b`, `a/b/c` for `a/b/c`.
fn folder_prefixes(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at]).chain(std::iter::once(path))
}

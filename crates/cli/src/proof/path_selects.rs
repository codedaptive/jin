//! path_selects: whether a path a call names reaches a check's cover set (spec s6).
use checks::{cover_item_covers, is_never_covered};

/// True when the repository-relative `path` reaches `cover`, a check's cover set as `selection_cover` gives it. A path
/// `is_never_covered` names (spec s4) reaches no cover, and the files of `tracked` it names are never counted. `None`
/// (the whole repository) is reached when some other file of `tracked` is at or under `path`. An item is reached when
/// it covers `path` itself (the path is at or under it, or a glob matches it or a folder above it), or covers a file of
/// `tracked` at or under `path`, so a folder holding a covered file reaches its check.
pub fn path_selects(cover: Option<&[String]>, tracked: &[String], path: &str) -> bool {
    if is_never_covered(path) {
        return false;
    }
    let mut files = tracked.iter().filter(|file| is_at_or_under(file, path) && !is_never_covered(file));
    match cover {
        None => files.next().is_some(),
        Some(items) => items
            .iter()
            .any(|item| cover_item_covers(item, path) || files.clone().any(|file| cover_item_covers(item, file))),
    }
}

/// `file` is `path` or lies under it, matched on whole segments.
fn is_at_or_under(file: &str, path: &str) -> bool {
    file.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

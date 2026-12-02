//! path_selects: whether a path a call names reaches a check's cover set (spec s6).
use checks::{cover_item_covers, is_never_covered};

/// True when the repository-relative `path` reaches `cover`, a check's cover set as `selection_cover` gives it: when a
/// file of `tracked` at or under `path`, and not one `is_never_covered` names (spec s4), is in the set. `None` (the
/// whole repository) takes in every such file; an item takes in a file it covers (`cover_item_covers`), so a folder
/// holding a covered file reaches its check. A path holding only never-covered files reaches no cover.
pub fn path_selects(cover: Option<&[String]>, tracked: &[String], path: &str) -> bool {
    let mut files = tracked.iter().filter(|file| is_at_or_under(file, path) && !is_never_covered(file));
    match cover {
        None => files.next().is_some(),
        Some(items) => files.any(|file| items.iter().any(|item| cover_item_covers(item, file))),
    }
}

/// `file` is `path` or lies under it, matched on whole segments.
fn is_at_or_under(file: &str, path: &str) -> bool {
    file.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

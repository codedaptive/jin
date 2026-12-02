//! unmatched_globs: the glob items of one check's `covers` that match none of the paths given, with their places.
use checks::{Check, CheckFile, Cover};

/// Each glob item of `check`'s `covers` list that covers none of `paths` outside what `checks::is_never_covered`
/// names (spec s4), in item order, with the 1-based line and
/// column of its opening quote in `files` (as `checks::cover_positions` gives it), or the check's own line and column
/// when the items cannot be placed. Path items and the other covers give none.
pub(crate) fn unmatched_globs<'a>(
    check: &'a Check,
    files: &[CheckFile],
    paths: &[String],
) -> Vec<(&'a str, usize, usize)> {
    let Cover::Paths(items) = &check.cover else {
        return Vec::new();
    };
    let positions = checks::cover_positions(files, check);
    let coverable: Vec<&str> = paths.iter().map(String::as_str).filter(|p| !checks::is_never_covered(p)).collect();
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| checks::is_cover_glob(item))
        .filter(|(_, item)| !coverable.iter().any(|p| checks::cover_item_covers(item, p)))
        .map(|(i, item)| {
            let (line, col) = positions.get(i).copied().unwrap_or((check.line, check.col));
            (item.as_str(), line, col)
        })
        .collect()
}

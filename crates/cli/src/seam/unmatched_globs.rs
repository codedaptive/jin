//! unmatched_globs: the glob items of one check's `covers` that match none of the paths given, with their places.
use checks::{Check, CheckIndex, Cover};
use std::cell::OnceCell;

/// Each glob item of `check`'s `covers` list that covers none of `paths` outside what `checks::is_never_covered`
/// names (spec s4), in item order, with the 1-based line and
/// column of its opening quote in the check files `index` holds (as `index.cover_positions` gives it), or the check's
/// own line and column when the items cannot be placed. Path items and the other covers give none.
/// `places` holds the check's item positions, filled from `index.cover_positions` the first time an item needs
/// placing and shared by every caller, so a check's file text is searched at most once, and not at all when every
/// glob matches.
pub(crate) fn unmatched_globs<'a>(
    check: &'a Check,
    places: &OnceCell<Vec<(usize, usize)>>,
    index: &CheckIndex<'_>,
    paths: &[String],
) -> Vec<(&'a str, usize, usize)> {
    let Cover::Paths(items) = &check.cover else {
        return Vec::new();
    };
    let coverable: Vec<&str> = paths.iter().map(String::as_str).filter(|p| !checks::is_never_covered(p)).collect();
    let unmatched: Vec<(usize, &String)> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| checks::is_cover_glob(item))
        .filter(|(_, item)| !coverable.iter().any(|p| checks::cover_item_covers(item, p)))
        .collect();
    if unmatched.is_empty() {
        return Vec::new();
    }
    let positions = places.get_or_init(|| index.cover_positions(check));
    unmatched
        .into_iter()
        .map(|(i, item)| {
            let (line, col) = positions.get(i).copied().unwrap_or((check.line, check.col));
            (item.as_str(), line, col)
        })
        .collect()
}

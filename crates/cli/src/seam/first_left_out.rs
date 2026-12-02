//! first_left_out: the first selected check that takes in a path the folder left out, for `ccjin run`'s refusal
//! (spec s8: a path under `covers` or `also` that is not checked out).
use checks::{cover_item_covers, is_never_covered, Check, Cover};

/// The first check of `selected`, in order, and the first path of `left_out`, in order, that its `covers` or `also`
/// take in, as (check id, path); `None` when no check takes in any of them. A path `is_never_covered` names is never
/// taken in; the whole repository takes in every other path; a package cover takes in what `package` resolves it to,
/// and nothing when it gives `None`. `starts` and pinning files are not looked at: the spec names covers and also.
pub(crate) fn first_left_out(
    selected: &[Check],
    left_out: &[String],
    package: &dyn Fn(&Check) -> Option<Vec<String>>,
) -> Option<(String, String)> {
    selected.iter().find_map(|check| {
        let covers = match &check.cover {
            Cover::Repository => None,
            Cover::Paths(items) => Some(items.clone()),
            Cover::Package(_) => Some(package(check).unwrap_or_default()),
        };
        let takes_in = |path: &str| match &covers {
            None => true,
            Some(items) => items.iter().any(|item| cover_item_covers(item, path)),
        } || check.also.iter().any(|item| cover_item_covers(item, path));
        left_out
            .iter()
            .find(|path| !is_never_covered(path) && takes_in(path))
            .map(|path| (check.id.clone(), path.clone()))
    })
}

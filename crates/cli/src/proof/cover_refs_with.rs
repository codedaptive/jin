//! cover_refs_with: the entries a check covers out of every entry git sees, borrowed, a package cover's paths given.
use checks::{cover_item_covers, is_never_covered, Check, Cover};
use receipts::{check_cover_paths, CoverEntry};

use super::pinning_for;

/// The entries of `entries` (every entry git sees: one folder read's, or a commit's) that `check` covers, borrowed
/// from `entries` in the given order, before receipts applies the ignore and also rules. `package` is a package
/// cover's paths, already worked out (`package_paths_at`): when given they are covered in place of the check's own
/// cover, and None covers as the check's cover is written. What `checks::is_never_covered` names is never covered,
/// whatever the cover, the whole repository included (spec s4). The paths are receipts' `check_cover_paths` with
/// `pinning_for`'s files, each matched as `checks::cover_item_covers` says: a glob from `covers` covers a path it
/// matches and everything under a folder it matches, any other path covers itself and everything under it,
/// `/`-bounded, and `""` or `"."` is the whole repository, so a package at the top of the repository is all of it.
/// A cover `check_cover_paths` gives as None (the whole repository) covers every other entry, submodules included.
/// The check's results file is never covered: the run writes it, so it is output, not code.
pub fn cover_refs_with<'e>(
    check: &Check,
    package: Option<&[String]>,
    entries: &'e [CoverEntry],
) -> Vec<&'e CoverEntry> {
    let pinning = pinning_for(check);
    let paths = match package {
        Some(package) => check_cover_paths(&Check { cover: Cover::Paths(package.to_vec()), ..check.clone() }, &pinning),
        None => check_cover_paths(check, &pinning),
    };
    entries
        .iter()
        .filter(|entry| !is_never_covered(&entry.path))
        .filter(|entry| check.results.as_deref() != Some(entry.path.as_str()))
        .filter(|entry| {
            paths.as_ref().is_none_or(|paths| paths.iter().any(|base| cover_item_covers(base, &entry.path)))
        })
        .collect()
}

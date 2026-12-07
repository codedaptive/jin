//! cover_refs_at: the entries a check covers out of every entry git sees, borrowed, reading a package's manifests
//! through the reader the caller gives.
use checks::{cover_item_covers, is_never_covered, package_cover, Check, Cover, RepoReader};
use receipts::{check_cover_paths, CoverEntry};

use super::pinning_for;

/// The entries of `entries` (every entry git sees: one folder read's, as `runners::FolderRead::entries` lends them,
/// or a commit's) that `check` covers, borrowed from `entries` in the given order, before receipts applies the ignore
/// and also rules. The covered-code hash comes from the runners crate; this subset only names which files changed
/// since a receipt, so it must be the set that hash was taken over, which `check_changed` checks before it names any.
/// What `checks::is_never_covered` names is never covered, whatever the cover, the whole repository included (spec
/// s4). The paths are receipts' `check_cover_paths` with `pinning_for`'s files, each matched as
/// `checks::cover_item_covers` says: a glob from `covers` covers a path it matches and everything under a folder it
/// matches, any other path covers itself and everything under it, `/`-bounded, and `""` or `"."` is the whole
/// repository. None (the whole repository) covers every other entry, submodules included. A package cover is first
/// resolved to its paths by `checks::package_cover`, and then covered as those paths are: a package at the top of the
/// repository is the whole repository. Its manifests are read through `manifests`, the reader the caller gives:
/// `runners::EntriesReader::at` over a folder read's entries under the repository's top, or `receipts::CommitReader`
/// over a commit. The resolver's error (a runner other than cargo, a package it cannot find, a manifest it cannot
/// read) is returned as it is. The check's results file is never covered: the run writes it, so it is output, not code.
pub fn cover_refs_at<'e>(
    manifests: &dyn RepoReader,
    check: &Check,
    entries: &'e [CoverEntry],
) -> Result<Vec<&'e CoverEntry>, String> {
    let pinning = pinning_for(check);
    let paths = match &check.cover {
        Cover::Package(_) => {
            let package = package_cover(check, manifests)?;
            check_cover_paths(&Check { cover: Cover::Paths(package), ..check.clone() }, &pinning)
        }
        Cover::Repository | Cover::Paths(_) => check_cover_paths(check, &pinning),
    };
    Ok(entries
        .iter()
        .filter(|entry| !is_never_covered(&entry.path))
        .filter(|entry| check.results.as_deref() != Some(entry.path.as_str()))
        .filter(|entry| {
            paths.as_ref().is_none_or(|paths| paths.iter().any(|base| cover_item_covers(base, &entry.path)))
        })
        .collect())
}

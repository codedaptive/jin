//! `covered_hash`: the covered-code hash of a folder's entries for one check.

use checks::{Check, Cover, RepoReader};
use receipts::{code_hash_borrowed, CoverEntry, CoverRules};

use super::in_cover::in_cover;

/// `receipts::code_hash_borrowed` over the entries `in_cover` keeps for `check`, borrowed rather than copied, with the
/// check's `ignore` and `also` as the rules (so an ignored file drops out unless `also` names it, and Jin's own folders
/// always drop out).
/// A package cover is first resolved by `checks::package_cover`, reading package manifests through `reader` (a reader
/// over all of `entries`); its error is returned as it is. `entries` are one folder read's, so every check hashed from
/// that read sees the same folder.
pub(crate) fn covered_hash(entries: &[CoverEntry], reader: &dyn RepoReader, check: &Check) -> Result<String, String> {
    let package = match check.cover {
        Cover::Package(_) => checks::package_cover(check, reader)?,
        Cover::Repository | Cover::Paths(_) => Vec::new(),
    };
    let covered: Vec<&CoverEntry> = entries.iter().filter(|entry| in_cover(&entry.path, check, &package)).collect();
    Ok(code_hash_borrowed(&covered, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() }))
}

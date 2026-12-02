//! `covered_hash`: the covered-code hash of a folder's entries for one check.

use checks::{Check, Cover};
use receipts::{code_hash, CoverEntry, CoverRules};

use super::entries_reader::EntriesReader;
use super::in_cover::in_cover;

/// `receipts::code_hash` over the entries `in_cover` keeps for `check`, with the check's `ignore` and `also` as
/// the rules (so an ignored file drops out unless `also` names it, and Jin's own folders always drop out).
/// A package cover is first resolved by `checks::package_cover`, reading through an `EntriesReader` over all of
/// `entries`; its error is returned as it is. `entries` are one folder read's, so every check hashed from that read
/// sees the same folder.
pub(crate) fn covered_hash(entries: &[CoverEntry], check: &Check) -> Result<String, String> {
    let package = match check.cover {
        Cover::Package(_) => checks::package_cover(check, &EntriesReader::new(entries))?,
        Cover::Repository | Cover::Paths(_) => Vec::new(),
    };
    let covered: Vec<CoverEntry> =
        entries.iter().filter(|entry| in_cover(&entry.path, check, &package)).cloned().collect();
    Ok(code_hash(&covered, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() }))
}

//! `covered_hash`: the covered-code hash of a folder's entries for one check.

use checks::Check;
use receipts::{code_hash, CoverEntry, CoverRules};

use super::in_cover::in_cover;

/// `receipts::code_hash` over the entries `in_cover` keeps for `check`, with the check's `ignore` and `also` as
/// the rules (so an ignored file drops out unless `also` names it, and Tensile's own folders always drop out).
pub(crate) fn covered_hash(entries: &[CoverEntry], check: &Check) -> String {
    let covered: Vec<CoverEntry> = entries.iter().filter(|entry| in_cover(&entry.path, check)).cloned().collect();
    code_hash(&covered, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() })
}

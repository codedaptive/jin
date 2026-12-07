//! `covered_hash_over`: the covered-code hash of a folder's entries for one check, over given package paths.

use checks::Check;
use receipts::{code_hash_borrowed, CoverEntry, CoverRules};

use super::in_cover::in_cover;

/// `receipts::code_hash_borrowed` over the entries `in_cover` keeps for `check`, borrowed rather than copied, with the
/// check's `ignore` and `also` as the rules (so an ignored file drops out unless `also` names it, and Jin's own folders
/// always drop out). `package` is what a package cover stands for (`package_paths`); it is not resolved here, so a
/// run's after-read hashes the paths the run's package resolved to before the run (spec s8).
pub(crate) fn covered_hash_over(entries: &[CoverEntry], check: &Check, package: &[String]) -> String {
    let covered: Vec<&CoverEntry> = entries.iter().filter(|entry| in_cover(&entry.path, check, package)).collect();
    code_hash_borrowed(&covered, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() })
}

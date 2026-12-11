//! `covered_hash_over`: the covered-code hash of a folder's entries for one check, over given package paths.

use checks::Check;
use receipts::{code_hash_borrowed, CoverEntry};

use super::covered_entries_for;

/// `receipts::code_hash_borrowed` over the entries `covered_entries_for` selects for `check`, borrowed rather than
/// copied, with the check's `ignore` and `also` as the rules.
/// `package` is what a package cover stands for (`package_paths`); it is not resolved here, so a run's after-read
/// hashes the paths the run's package resolved to before the run (spec s8).
pub(crate) fn covered_hash_over(entries: &[CoverEntry], check: &Check, package: &[String]) -> String {
    let (rules, covered) = covered_entries_for(entries, check, package);
    code_hash_borrowed(&covered, &rules)
}

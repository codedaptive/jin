//! `covered_hash_over`: the covered-code hash of a folder's entries for one check, over given package paths.

use checks::{in_cover, Check};
use receipts::{code_hash_borrowed, CoverEntry, CoverRules};

use crate::run::pinning_files_for;

/// `receipts::code_hash_borrowed` over the entries `checks::in_cover` keeps for `check` (its runner's pinning files
/// from `pinning_files_for`), borrowed rather than copied, with the check's `ignore` and `also` as the rules (so an
/// ignored file drops out unless `also` names it, and Jin's own folders always drop out). `package` is what a package
/// cover stands for (`package_paths`); it is not resolved here, so a run's after-read hashes the paths the run's
/// package resolved to before the run (spec s8).
pub(crate) fn covered_hash_over(entries: &[CoverEntry], check: &Check, package: &[String]) -> String {
    let pins = pinning_files_for(check.runner.as_deref());
    let covered: Vec<&CoverEntry> =
        entries.iter().filter(|entry| in_cover(&entry.path, check, package, pins)).collect();
    code_hash_borrowed(&covered, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() })
}

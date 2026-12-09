//! `covered_hash_over`: the covered-code hash of a folder's entries for one check, over given package paths.

use checks::Check;
use receipts::{check_cover_rules, code_hash_borrowed, CoverEntry};

use super::takes_in_with;
use crate::run::pinning_files_for;

/// `receipts::code_hash_borrowed` over the entries `takes_in_with` keeps for `check`, borrowed rather than copied,
/// with the check's `ignore` and `also` as the rules; the pinning files and rules are built once for all entries.
/// `package` is what a package cover stands for (`package_paths`); it is not resolved here, so a run's after-read
/// hashes the paths the run's package resolved to before the run (spec s8).
pub(crate) fn covered_hash_over(entries: &[CoverEntry], check: &Check, package: &[String]) -> String {
    let pins = pinning_files_for(check.runner.as_deref());
    let rules = check_cover_rules(check);
    let covered: Vec<&CoverEntry> =
        entries.iter().filter(|entry| takes_in_with(&entry.path, check, package, pins, &rules)).collect();
    code_hash_borrowed(&covered, &rules)
}

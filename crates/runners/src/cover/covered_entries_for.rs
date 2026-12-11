//! `covered_entries_for`: the entries a check covers over given package paths, with the cover rules it selected with.

use checks::Check;
use receipts::{check_cover_rules, CoverEntry, CoverRules};

use super::takes_in_with;
use crate::run::pinning_files_for;

/// The entries `takes_in_with` keeps for `check` over `package`, in input order and borrowed, and the check's
/// `ignore` and `also` as the `CoverRules` they were kept with; the runner's pinning files and the rules are built once
/// for all entries.
pub(crate) fn covered_entries_for<'a>(
    entries: &'a [CoverEntry],
    check: &Check,
    package: &[String],
) -> (CoverRules, Vec<&'a CoverEntry>) {
    let pins = pinning_files_for(check.runner.as_deref());
    let rules = check_cover_rules(check);
    let covered = entries.iter().filter(|entry| takes_in_with(&entry.path, check, package, pins, &rules)).collect();
    (rules, covered)
}

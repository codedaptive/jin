//! `sort_reads`: which of a learning run's reads its check's cover leaves out, and which its `ignore` takes out.

use std::collections::BTreeSet;

use checks::{in_cover, is_never_covered, Check};
use receipts::{check_cover_rules, is_covered_path};

use crate::run::pinning_files_for;

/// Sorts the repository-relative paths of `read` into (left out, ignored) for `check`, whose package cover stands for
/// `package` (read only for `Cover::Package`). A path is in neither when git does not track it (`tracked`), it is
/// Jin's own (`checks::is_never_covered`), it is in `way_finding` (the runner finding its way), it is the check's
/// results file, or the cover holds it and `ignore` does not take it out. A path the cover holds that `ignore` takes
/// out is ignored; a path the cover leaves out is left out, whatever `ignore` says of it. What `ignore` takes out is
/// the hash's rule (spec s8): an `ignore` pattern matches the path and no `also` item covers it,
/// so the path is not `receipts::is_covered_path`.
pub(crate) fn sort_reads(
    read: &BTreeSet<String>,
    tracked: &BTreeSet<String>,
    check: &Check,
    package: &[String],
    way_finding: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut left_out = BTreeSet::new();
    let mut ignored = BTreeSet::new();
    let pins = pinning_files_for(check.runner.as_deref());
    let rules = check_cover_rules(check);
    for path in read {
        if !tracked.contains(path)
            || is_never_covered(path)
            || way_finding.contains(path)
            || is_results_file(path, check)
        {
            continue;
        }
        let covered = in_cover(path, check, package, pins);
        let taken_out = covered && !is_covered_path(path, &rules);
        if covered && !taken_out {
            continue;
        }
        if taken_out {
            ignored.insert(path.clone());
        } else {
            left_out.insert(path.clone());
        }
    }
    (left_out, ignored)
}

/// Spec s8: the check's results file is what the run writes, never reported.
fn is_results_file(path: &str, check: &Check) -> bool {
    check.results.as_deref() == Some(path)
}

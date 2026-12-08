//! `sort_reads`: which of a learning run's reads its check's cover leaves out, and which its `ignore` takes out.

use std::collections::BTreeSet;

use checks::{cover_item_covers, in_cover, is_never_covered, Check};
use receipts::ignore_matches;

use crate::run::pinning_files_for;

/// Sorts the repository-relative paths of `read` into (left out, ignored) for `check`, whose package cover stands for
/// `package` (read only for `Cover::Package`). A path is in neither when git does not track it (`tracked`), it is
/// Jin's own (`checks::is_never_covered`), it is in `way_finding` (the runner finding its way), it is the check's
/// results file, or the cover holds it and `ignore` does not take it out. A path the cover holds that `ignore` takes
/// out is ignored; a path the cover leaves out is left out, whatever `ignore` says of it.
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
    for path in read {
        if !tracked.contains(path)
            || is_never_covered(path)
            || way_finding.contains(path)
            || is_results_file(path, check)
        {
            continue;
        }
        let covered = in_cover(path, check, package, pins);
        let taken_out = covered && ignore_takes_out(path, check);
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

/// The designer's rule (spec s8, designer 2026-12-02): the check's results file is what the run writes, never reported.
fn is_results_file(path: &str, check: &Check) -> bool {
    check.results.as_deref() == Some(path)
}

/// The designer's rule (spec s8, designer 2026-12-02): an `ignore` pattern matches `path` and no `also` item covers it.
/// `sort_reads` asks it only of a path the cover holds; such a path is reported apart, as `ignored`.
fn ignore_takes_out(path: &str, check: &Check) -> bool {
    check.ignore.iter().any(|pattern| ignore_matches(pattern, path))
        && !check.also.iter().any(|item| cover_item_covers(item, path))
}

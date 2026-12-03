//! ran_broken: what `ccjin run` says of a check whose run could not be made (spec s7, s10).
use super::moved_results_text::moved_results_text;
use crate::report::{CheckReport, Verdict};
use std::path::Path;

/// `base` with the verdict broken and `error` as the reason. A run that moved an earlier results file before it
/// failed still names where it went (spec s10), relative to `top` (`moved_results_text`); `moved` is None when it
/// moved none.
pub(super) fn ran_broken(base: CheckReport, error: &receipts::RunError, moved: Option<&Path>, top: &Path) -> CheckReport {
    CheckReport {
        verdict: Verdict::Receipt(receipts::Verdict::Broken),
        reason: Some(error.to_string()),
        moved_results: moved_results_text(moved, top),
        ..base
    }
}

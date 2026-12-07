//! broken_reply: what `ccjin run` replies for a check whose run could not be made (spec s7, s10).
use super::ran_broken::ran_broken;
use crate::report::CheckReport;
use crate::savings::RunCount;
use receipts::RunError;
use std::path::{Path, PathBuf};

/// The reply to a run that could not be made: `ran_broken`'s broken report over `base`, naming the results file the
/// run moved relative to `top`, and no count.
pub(super) fn broken_reply(
    base: CheckReport,
    error: &RunError,
    moved: Option<PathBuf>,
    top: &Path,
) -> (CheckReport, Option<RunCount>) {
    (ran_broken(base, error, moved.as_deref(), top), None)
}

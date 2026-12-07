//! verb_checks: `ccjin checks`, every declared check or the problems in the check files, naming too the files under
//! validation/jin/ that are not receipts (exit 2) or that it cannot read (exit 5).
use super::{answer_from_report, seam_answer, Answer};
use crate::args::ChecksArgs;
use crate::report::Report;
use crate::seam::Proving;
use std::path::Path;

/// Every check declared under `folder` through `world`. No saving.
pub fn verb_checks(args: &ChecksArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.checks(folder) {
        Ok(checks) => answer_from_report(&Report { verb: "checks", checks, ..Report::default() }, args.json),
        Err(e) => seam_answer(&e, "checks", args.json),
    }
}

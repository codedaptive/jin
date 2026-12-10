//! verb_status: `ccjin status`, what is proven on the code as it stands; starts no check
//! (unless `--anywhere`, the seam asks this machine's tools their versions).
use super::{answer_from_report, seam_answer, Answer};
use crate::args::StatusArgs;
use crate::report::Report;
use crate::seam::Proving;
use std::path::Path;

/// The selected checks' answers from their receipts through `world`. No saving: nothing ran to count against.
pub fn verb_status(args: &StatusArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.status(folder, args) {
        Ok(checks) => answer_from_report(
            &Report { verb: "status", checks, asked: args.selectors.clone(), ..Report::default() },
            args.json,
        ),
        Err(e) => seam_answer(&e, "status", args.json),
    }
}

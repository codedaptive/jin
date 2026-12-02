//! verb_proven: `ccjin proven <commit>`, the proof at a commit from its own receipts; starts no check
//! (under `--here` the seam asks this machine's tools their versions).
use super::{answer_from_report, seam_answer, Answer};
use crate::args::ProvenArgs;
use crate::report::Report;
use crate::seam::Proving;
use std::path::Path;

/// Each check's proof at `args.commit` through `world`, with the commit named in the report. No saving.
pub fn verb_proven(args: &ProvenArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.proven(folder, args) {
        Ok(checks) => {
            let report = Report { verb: "proven", checks, commit: Some(args.commit.clone()), ..Report::default() };
            answer_from_report(&report, args.json)
        }
        Err(e) => seam_answer(&e, "proven", args.json),
    }
}

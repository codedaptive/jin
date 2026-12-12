use super::{answer_from_report, seam_answer, Answer};
use crate::args::ChecksArgs;
use crate::report::Report;
use crate::seam::Proving;
use std::path::Path;

pub fn verb_checks(args: &ChecksArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.checks_reply(folder) {
        Ok((checks, notes)) => answer_from_report(&Report { verb: "checks", checks, notes, ..Report::default() }, args.json),
        Err(e) => seam_answer(&e, "checks", args.json),
    }
}

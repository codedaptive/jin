//! verb_init: `ccjin init`, setting up the repository for ccjin.
use super::{init_json::init_json, init_plain::init_plain, seam_answer, Answer};
use crate::args::InitArgs;
use crate::seam::Proving;
use std::path::Path;

/// Sets up the repository holding `folder` through `world`, with its options, and says what it did, exit 0; what
/// stopped it is answered as the seam's error. No saving.
pub fn verb_init(args: &InitArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.init_with(folder, args) {
        Ok(outcome) => {
            let stdout = if args.json { init_json(&outcome) } else { init_plain(&outcome) };
            Answer { stdout, ..Answer::default() }
        }
        Err(e) => seam_answer(&e, "init", args.json),
    }
}

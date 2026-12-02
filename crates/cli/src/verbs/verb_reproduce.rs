//! verb_reproduce: `ccjin reproduce`, one check run again at a commit and compared with a receipt or a
//! claim (spec s14).
use super::{seam_answer, Answer};
use crate::args::ReproduceArgs;
use crate::exit::reproduce_exit;
use crate::report::{reproduce_json, reproduce_plain};
use crate::seam::Proving;
use std::path::Path;

/// The reproduce `world` answers for `args`, with the exit code and next step `reproduce_exit` gives it. No saving.
pub fn verb_reproduce(args: &ReproduceArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.reproduce(folder, args) {
        Ok(r) => {
            let (status, next) = reproduce_exit(&r);
            let code = status as u8;
            let stdout = if args.json { reproduce_json(&r, code, &next) } else { reproduce_plain(&r, &next) };
            Answer { stdout, code, ..Answer::default() }
        }
        Err(e) => seam_answer(&e, "reproduce", args.json),
    }
}

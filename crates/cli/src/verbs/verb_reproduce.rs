//! verb_reproduce: `ccjin reproduce`, one check run again at a commit and compared with a receipt or a
//! claim (spec s14).
use super::{no_check_file_at_reply::no_check_file_at_reply, seam_answer, Answer};
use crate::args::ReproduceArgs;
use crate::exit::reproduce_exit;
use crate::moot::reproduce_events;
use crate::report::{reproduce_json, reproduce_plain};
use crate::seam::{Proving, SeamError};
use std::path::Path;

/// The reproduce `world` answers for `args`, with the exit code and next step `reproduce_exit` gives it. No saving.
/// A receipt reproduced at its own commit (no `--at`) whose commit has no jin.toml while HEAD's tree holds one is
/// answered with `--at HEAD` as the next step (spec s14); a claim, `--at`, and every other error get `seam_answer`'s
/// answer. A report never exits 2, so its answer always carries its events for MOOT-aware mode (`reproduce_events`);
/// an error carries an empty list, and none when it exits 2.
pub fn verb_reproduce(args: &ReproduceArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match (world.reproduce(folder, args), &args.receipt) {
        (Ok(r), _) => {
            let (status, next) = reproduce_exit(&r);
            let code = status as u8;
            let stdout = if args.json { reproduce_json(&r, code, &next) } else { reproduce_plain(&r, &next) };
            Answer { stdout, code, moot: Some(reproduce_events(&r)), ..Answer::default() }
        }
        (Err(e), receipt) => {
            let answer = match (e, receipt) {
                (SeamError::NoCheckFileAtReceipt(commit), Some(id)) => no_check_file_at_reply(&commit, id, args.json),
                (e, _) => seam_answer(&e, "reproduce", args.json),
            };
            Answer { moot: (answer.code != 2).then(Vec::new), ..answer }
        }
    }
}

//! verb_clean: `ccjin clean`, the store's old logs and moved results files removed; receipts are kept.
use super::{seam_answer, Answer};
use crate::args::CleanArgs;
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::report::{clean_json, clean_plain};
use crate::seam::{Proving, SeamError};
use receipts::Swept;
use std::path::Path;

/// The age past which clean removes what it may when `--older-than` is not given: 30 days, in milliseconds (spec s6).
const THIRTY_DAYS_MS: u64 = 2_592_000_000;

/// What `world` removed for `args` from the store of the repository holding `folder`, and what it could not remove
/// or list. With nothing failed: exit 0, next `ccjin run`. With anything failed, the partial answer: every removed
/// and failed path, exit 5, next to run clean again. A `SeamError::Broke` (the store cannot be opened, or git broke)
/// is clean's own broken answer (5); any other seam error is answered as the seam's.
pub fn verb_clean(args: &CleanArgs, world: &dyn Proving, folder: &Path) -> Answer {
    let age = args.older_than_ms.unwrap_or(THIRTY_DAYS_MS);
    match world.clean(folder, age) {
        Ok(swept) => swept_answer(&swept, age, args.json),
        Err(SeamError::Broke(reason)) => broken(&reason, args.json),
        Err(e) => seam_answer(&e, "clean", args.json),
    }
}

/// Clean's answer for what `swept` holds: exit 0 and next `ccjin run` with nothing failed, else exit 5 and next to
/// run clean again.
fn swept_answer(swept: &Swept, age: u64, json: bool) -> Answer {
    let (code, next) = match swept.failed.len() {
        0 => (0, "ccjin run".to_owned()),
        1 => {
            (ExitStatus::Broke as u8, "1 path in the store could not be removed or listed; run ccjin clean again".to_owned())
        }
        n => {
            (ExitStatus::Broke as u8, format!("{n} paths in the store could not be removed or listed; run ccjin clean again"))
        }
    };
    let stdout = if json { clean_json(swept, age, code, &next) } else { clean_plain(swept, age, &next) };
    Answer { stdout, code, ..Answer::default() }
}

/// Clean's answer when it could not finish for `reason`: exit 5, next to run clean again.
fn broken(reason: &str, json: bool) -> Answer {
    let code = ExitStatus::Broke as u8;
    let next = format!("{reason}; run ccjin clean again");
    let stdout = if json {
        let members = vec![
            ("verb".to_owned(), JsonValue::Str("clean".to_owned())),
            ("error".to_owned(), JsonValue::Str("broken".to_owned())),
            ("reason".to_owned(), JsonValue::Str(reason.to_owned())),
            ("exit".to_owned(), JsonValue::Int(i64::from(code))),
            ("next".to_owned(), JsonValue::Str(next)),
        ];
        format!("{}\n", json_text(&JsonValue::Obj(members)))
    } else {
        format!("ccjin: clean cannot finish: {reason}\nnext: {next}\n")
    };
    Answer { stdout, code, ..Answer::default() }
}

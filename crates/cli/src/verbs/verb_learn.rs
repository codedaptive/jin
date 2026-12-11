//! verb_learn: `ccjin learn`, each selected check run under the tracer, once, and on macOS a cargo build once more
//! (spec s8, "A learning run"), to find what its cover leaves out.
//! No sibling ZUT: its tests would need a fake of the zone's own seam (`Proving`), which makes them ZITs (rule 11).
//! integration::learn_verb_tests and integration::moot_mode_tests prove it; its parts are proved by the learn_report,
//! learn_exit and learn_next tests.
use super::{learn_report::learn_report, seam_answer, Answer};
use crate::args::LearnArgs;
use crate::exit::{learn_exit, learn_next};
use crate::moot::learn_events;
use crate::report::{render_json, render_plain};
use crate::seam::Proving;
use std::path::Path;

/// The learning runs `world` makes for `args`, with the exit code `learn_exit` gives them and its next step; what
/// stopped the runs is answered as the seam's error. It writes no receipt: no saving and no line in the record of runs.
/// The answer carries its events for MOOT-aware mode (`learn_events`) unless it exits 2 with no path left out of a
/// cover: a cover gap is exit 2 and still files. A seam error carries an empty list, and none when it exits 2.
pub fn verb_learn(args: &LearnArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.learn(folder, args) {
        Ok(outcomes) => {
            let report = learn_report(&outcomes);
            let status = learn_exit(&outcomes);
            let next = learn_next(&outcomes, &args.selectors, status);
            let code = status as u8;
            let stdout = if args.json { render_json(&report, code, &next, None) } else { render_plain(&report, &next) };
            let files = code != 2 || outcomes.iter().any(|o| !o.left_out.is_empty());
            Answer { stdout, code, moot: files.then(|| learn_events(&outcomes)), ..Answer::default() }
        }
        Err(e) => {
            let answer = seam_answer(&e, "learn", args.json);
            Answer { moot: (answer.code != 2).then(Vec::new), ..answer }
        }
    }
}

//! verb_learn: `ccjin learn`, each selected check run once under the tracer to find what its cover leaves out (spec
//! s8, "A learning run").
//! No sibling unit test: it needs the seam. integration::learn_verb_tests proves it; its parts are proved by the
//! learn_report, learn_exit and learn_next tests.
use super::{learn_report::learn_report, seam_answer, Answer};
use crate::args::LearnArgs;
use crate::exit::{learn_exit, learn_next};
use crate::moot::learn_events;
use crate::report::{render_json, render_plain};
use crate::seam::Proving;
use std::path::Path;

/// The learning runs `world` makes for `args`, with the exit code `learn_exit` gives them and its next step; what
/// stopped the runs is answered as the seam's error. It writes no receipt: no saving and no line in the record of runs.
/// The answer carries its events for MOOT-aware mode (`learn_events`); a seam error carries an empty list, and none
/// when it exits 2.
pub fn verb_learn(args: &LearnArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.learn(folder, args) {
        Ok(outcomes) => {
            let report = learn_report(&outcomes);
            let status = learn_exit(&outcomes);
            let next = learn_next(&outcomes, &args.selectors, status);
            let code = status as u8;
            let stdout = if args.json { render_json(&report, code, &next, None) } else { render_plain(&report, &next) };
            Answer { stdout, code, moot: Some(learn_events(&outcomes)), ..Answer::default() }
        }
        Err(e) => {
            let answer = seam_answer(&e, "learn", args.json);
            Answer { moot: (answer.code != 2).then(Vec::new), ..answer }
        }
    }
}

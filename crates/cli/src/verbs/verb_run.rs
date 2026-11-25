//! verb_run: `ccjin run`, its answer and its saving (spec s5, s16).
use super::{answer_from_report, seam_answer, Answer};
use crate::args::RunArgs;
use crate::exit::{exit_status_for, next_step};
use crate::report::{render_json, Report};
use crate::savings::{saved_json, savings_from, savings_line};
use crate::seam::Proving;
use std::path::Path;

/// Runs the selected checks through `world` and answers them. When at least one run was made or answered (K >= 1)
/// and the exit is not 2, the answer carries the saving: X counts the characters of what ccjin prints, in text the
/// whole stdout after the line, in JSON the object without `saved`, which is then printed with `saved`.
pub fn verb_run(args: &RunArgs, world: &dyn Proving, folder: &Path) -> Answer {
    let outcome = match world.run(folder, args) {
        Ok(outcome) => outcome,
        Err(e) => return seam_answer(&e, "run", args.json),
    };
    let report = Report { verb: "run", checks: outcome.reports, partial: args.failed, ..Report::default() };
    let answer = answer_from_report(&report, args.json);
    if outcome.counts.is_empty() || answer.code == 2 {
        return answer;
    }
    let output_chars = u64::try_from(answer.stdout.chars().count()).unwrap_or(u64::MAX);
    let savings = savings_from(&outcome.counts, output_chars);
    if !args.json {
        return Answer { savings: Some(savings), line: Some(savings_line(&savings)), ..answer };
    }
    let next = next_step(&report, exit_status_for(&report));
    let saved = saved_json(&outcome.counts, &savings);
    Answer { stdout: render_json(&report, answer.code, &next, Some(saved)), savings: Some(savings), ..answer }
}

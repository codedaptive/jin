//! verb_run: `ccjin run`, its answer, its line for the record of runs, its events for MOOT-aware mode, and its saving,
//! counted once per session or working folder (spec s5, s16).
use super::{answer_from_report, seam_answer, Answer};
use crate::args::RunArgs;
use crate::exit::{exit_status_for, next_step};
use crate::moot::check_events;
use crate::report::{render_json, Report};
use crate::savings::{claim_credit, counted_runs, runs_checks_from, saved_json, savings_from, savings_line, RunsCall};
use crate::seam::Proving;
use std::path::Path;

/// Runs the selected checks through `world` and answers them, with the problems that kept a check from running (files
/// that are not receipts in its folder, exit 2, next: the first one's fix). An exit of 2 with no check answered or run
/// carries no line for the record of runs, no saving and claims nothing. Any other answer, an exit of 2 beside checks
/// that ran or answered included, carries the call's line (`runs`): on a seam error no top and no checks, else the
/// store's top and one entry per report (`runs_checks_from`). An answer from the report carries its checks' events
/// for MOOT-aware mode (`check_events`, maybe none), and none when it exits 2; a seam error carries an empty list,
/// and none when it exits 2.
/// Otherwise the runs made or answered are credited in the ledger under the run's working-copy root to the place:
/// `session` when set and not empty, else `folder` (`counted_runs`, `claim_credit`; with no store opened the ledger
/// counts as empty). With none credited, the answer is the plain one. Else it carries the saving of the credited
/// runs: X counts the characters of what ccjin prints, in text the whole stdout after the line, in JSON the object
/// without `saved`, which is then printed with `saved`.
pub fn verb_run(args: &RunArgs, world: &dyn Proving, folder: &Path, session: Option<&str>) -> Answer {
    let outcome = match world.run(folder, args) {
        Ok(outcome) => outcome,
        Err(e) => {
            let answer = seam_answer(&e, "run", args.json);
            let carried = answer.code != 2;
            return Answer { runs: carried.then(RunsCall::default), moot: carried.then(Vec::new), ..answer };
        }
    };
    let (checks, problems) = (outcome.reports, outcome.problems);
    let asked = args.selectors.clone();
    let report = Report { verb: "run", checks, problems, partial: args.failed, asked, ..Report::default() };
    let answer = answer_from_report(&report, args.json);
    let moot = (answer.code != 2).then(|| report.checks.iter().flat_map(check_events).collect());
    let answer = Answer { moot, ..answer };
    if answer.code == 2 && report.checks.is_empty() {
        return answer;
    }
    let runs = Some(RunsCall {
        top: outcome.top.as_ref().map(|top| top.display().to_string()),
        checks: runs_checks_from(&report.checks, &outcome.counts),
    });
    let answer = Answer { runs, ..answer };
    let top = outcome.top.as_deref();
    let place = session.filter(|s| !s.is_empty()).map_or_else(|| folder.display().to_string(), str::to_string);
    let counted = counted_runs(&place, &outcome.counts, &mut |s, c| top.is_none_or(|top| claim_credit(top, s, c)));
    if counted.is_empty() {
        return answer;
    }
    let output_chars = u64::try_from(answer.stdout.chars().count()).unwrap_or(u64::MAX);
    let savings = savings_from(&counted, output_chars);
    if !args.json {
        return Answer { savings: Some(savings), line: Some(savings_line(&savings)), ..answer };
    }
    let next = next_step(&report, exit_status_for(&report));
    let saved = saved_json(&counted, &savings);
    Answer { stdout: render_json(&report, answer.code, &next, Some(saved)), savings: Some(savings), ..answer }
}

//! learn_outcome_from: one check's learning run, as the report shows it.
use super::check_base::check_base;
use super::glob_free_folder::glob_free_folder;
use super::moved_results_text::moved_results_text;
use super::problem_from_checks::problem_from_checks;
use super::LearnOutcome;
use crate::report::{CheckReport, Verdict};
use receipts::{DurationWord, Verdict as R};
use std::path::Path;
use std::time::Duration;

/// `learned`, the learning run of `check`, as a `LearnOutcome`. The report is `check_base(check)` with the run's
/// verdict; a verdict other than proven or flaky (every test passed in the end, so the run ended as a proven one does,
/// spec s8, s9) carries the outcome's reason when it has one, and `not available` names the
/// reason as the tool to install. A run that started gives its wall rounded to whole seconds, `measured`. A run that
/// never started and is not `not available`, `broken` or `hung` is `broken`, "the run did not start": a run that was
/// not seen is never counted as passing. Each path the cover holds and `ignore` takes out is a note, in order; each
/// path the cover leaves out is a problem at the check's place, whose fix is the `also` line: for a path holding `*`
/// or `?`, which `also` cannot hold, the line names the nearest folder above it that holds neither
/// (`glob_free_folder`). `unseen` and `read_error` are as given, and so is `rebuilt`, whether the check's second
/// learning run compiled again. Where the run moved an earlier results file is named relative to `top`, the
/// repository's top (`moved_results_text`).
pub(crate) fn learn_outcome_from(
    check: &checks::Check,
    learned: runners::LearnRun,
    top: &Path,
    rebuilt: bool,
) -> LearnOutcome {
    let run = learned.run;
    let started = run.report.is_some();
    let (verdict, reason) = match run.outcome.verdict {
        R::NotAvailable | R::Broken | R::Hung => (run.outcome.verdict, run.outcome.reason),
        _ if !started => (R::Broken, "the run did not start".to_string()),
        verdict => (verdict, run.outcome.reason),
    };
    let report = CheckReport {
        verdict: Verdict::Receipt(verdict),
        reason: (!matches!(verdict, R::Proven | R::Flaky) && !reason.is_empty()).then(|| reason.clone()),
        missing_tool: (verdict == R::NotAvailable).then(|| reason.clone()),
        // Rounds half up; the sum saturates, so no wall overflows it.
        ran_seconds: run.report.as_ref().map(|r| r.wall.saturating_add(Duration::from_millis(500)).as_secs()),
        ran_duration: started.then_some(DurationWord::Measured),
        moved_results: moved_results_text(run.moved_results.as_deref(), top),
        notes: learned.ignored.iter().map(|p| format!("read {p}, which its ignore takes out of the cover")).collect(),
        ..check_base(check)
    };
    let left_out = learned
        .left_out
        .iter()
        .map(|path| {
            problem_from_checks(&checks::Problem {
                file: check.file.clone(),
                line: check.line,
                col: check.col,
                what: format!("check {} read {path}, which its cover leaves out", check.id),
                fix: match checks::is_cover_glob(path) {
                    true => format!("add \"{}\" to also", glob_free_folder(path)),
                    false => format!("add \"{path}\" to also"),
                },
            })
        })
        .collect();
    LearnOutcome { report, left_out, unseen: learned.unseen, read_error: learned.read_error, rebuilt }
}

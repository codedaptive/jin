//! show_standing: the exit code a found receipt earns for `ccjin show`, and the step that replaces the view's own.
use crate::exit::{exit_status_for, next_step, ExitStatus};
use crate::report::{CheckReport, Report, Verdict};
use crate::run_step;
use crate::seam::Shown;

/// When the check's receipts disagree (only ever so by check), 5 and the step that settles it, `run_step`'s with
/// `--fresh`. Otherwise the receipt is answered as `ccjin run` answers one check: its code from the receipt's verdict
/// (spec s9), by id or by check, with no step of its own; a `flaky` receipt where flaky does not count
/// (`shown.flaky_counts`, always false by id) is 7 with the step that names the check, or for an ad hoc check
/// (`shown.adhoc`, its command words) the receipt's id, since no selector names an ad hoc check. A pass (`proven`, or
/// `flaky` where flaky counts) found for a check still owed another platform's proof (spec s12) is unproven, 6, with
/// `ccjin run`'s step that names each owed platform. Owed counts only beside a pass, so any other receipt keeps its own
/// code.
pub(crate) fn show_standing(shown: &Shown) -> (ExitStatus, Option<String>) {
    if shown.disputed {
        let run = run_step(&shown.receipt.check.id, &shown.adhoc, &["--fresh"]);
        let step = format!("receipts disagree on this code: {run} settles it");
        return (ExitStatus::Broke, Some(step));
    }
    let verdict = shown.receipt.outcome.verdict;
    let pass = verdict == receipts::Verdict::Proven || (verdict == receipts::Verdict::Flaky && shown.flaky_counts);
    let owed = shown.for_check && !shown.owed.is_empty() && pass;
    let check = CheckReport {
        id: shown.receipt.check.id.clone(),
        verdict: if owed { Verdict::Unproven } else { Verdict::Receipt(verdict) },
        owed: if owed { shown.owed.clone() } else { vec![] },
        flaky_counts: shown.flaky_counts,
        receipt: (!shown.adhoc.is_empty()).then(|| shown.receipt.id.clone()),
        adhoc: shown.adhoc.clone(),
        ..CheckReport::default()
    };
    let report = Report { verb: "show", checks: vec![check], ..Report::default() };
    let status = exit_status_for(&report);
    (status, matches!(status, ExitStatus::Unproven | ExitStatus::Flaky).then(|| next_step(&report, status)))
}

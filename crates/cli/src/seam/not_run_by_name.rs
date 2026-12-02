//! not_run_by_name: a `--failed` run's report when tests it asked for by name did not run (spec s13 `--failed`).
use crate::report::{CheckReport, Verdict};

/// `report` unproven when its verdict is proven and `unrun` names tests that did not run: a pass proves nothing of
/// them. The reason names them and the whole run of check `id`. Any other verdict, or nothing in `unrun`, leaves
/// `report` as it is: a run that failed, broke or could not start says so itself.
pub(crate) fn not_run_by_name(report: CheckReport, unrun: &[String], id: &str) -> CheckReport {
    if unrun.is_empty() || report.verdict != Verdict::Receipt(receipts::Verdict::Proven) {
        return report;
    }
    let reason = format!("--failed could not run {} by name: run the whole check: ccjin run {id}", unrun.join(", "));
    CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..report }
}

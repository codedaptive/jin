//! not_run_by_name: a `--failed` run's report when tests it asked for by name did not run (spec s13 `--failed`).
use crate::report::{CheckReport, Verdict};
use crate::run_step;

/// `report` unproven when its verdict is a pass (proven, or flaky where flaky counts for the check:
/// `report.flaky_counts`, spec s9) and `unrun` names tests that did not run: a pass proves nothing of them. The reason
/// names them and the whole run of the report's check (`run_step` over its id and its ad hoc words). Any other
/// verdict, or nothing in `unrun`, leaves `report` as it is: a run that failed, broke, could not start, or is flaky
/// where flaky does not count says so itself.
pub(crate) fn not_run_by_name(report: CheckReport, unrun: &[String]) -> CheckReport {
    let pass = match report.verdict {
        Verdict::Receipt(receipts::Verdict::Proven) => true,
        Verdict::Receipt(receipts::Verdict::Flaky) => report.flaky_counts,
        _ => false,
    };
    if unrun.is_empty() || !pass {
        return report;
    }
    let reason = format!(
        "--failed could not run {} by name: run the whole check: {}",
        unrun.join(", "),
        run_step(&report.id, &report.adhoc, &[])
    );
    CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..report }
}

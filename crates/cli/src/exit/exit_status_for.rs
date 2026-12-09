//! exit_status_for: the exit code a report earns, the first that applies (spec s9).
use super::ExitStatus;
use crate::report::{Report, Verdict};
use receipts::Verdict as R;

/// The status for `r`, tried in the spec's order: problems or no checks (2), a failure (1), a hang, a break or a
/// disputed check (5), a missing tool (3), no tests (4), a flaky check that flaky does not count for (7), unproven or
/// a partial run that passed (6), else proven (0): a flaky check that flaky counts for is proven.
/// For `ccjin checks` nothing ran, so its checks are unproven by nature and that alone never gives 6: a sound set of
/// check files is 0.
pub fn exit_status_for(r: &Report) -> ExitStatus {
    if !r.problems.is_empty() || r.checks.is_empty() {
        return ExitStatus::Usage;
    }
    let any = |wanted: &[Verdict]| r.checks.iter().any(|c| wanted.contains(&c.verdict));
    if any(&[Verdict::Receipt(R::Failed)]) {
        ExitStatus::Failed
    } else if any(&[Verdict::Receipt(R::Hung), Verdict::Receipt(R::Broken), Verdict::Disputed]) {
        ExitStatus::Broke
    } else if any(&[Verdict::Receipt(R::NotAvailable)]) {
        ExitStatus::NotAvailable
    } else if any(&[Verdict::Receipt(R::NoTests)]) {
        ExitStatus::NoTests
    } else if r.checks.iter().any(|c| c.verdict == Verdict::Receipt(R::Flaky) && !c.flaky_counts) {
        ExitStatus::Flaky
    } else if (r.verb != "checks" && any(&[Verdict::Unproven])) || r.partial {
        // Every check here is proven, flaky where flaky counts, or unproven; a partial run's pass still does not prove the whole check.
        ExitStatus::Unproven
    } else {
        ExitStatus::Proven
    }
}

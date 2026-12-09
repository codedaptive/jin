//! learn_exit: the exit code of a `ccjin learn` answer, the first that applies (spec s8, "A learning run").
use super::ExitStatus;
use crate::report::Verdict;
use crate::seam::LearnOutcome;
use receipts::Verdict as R;

/// In order: no check selected (2); a check read a path its cover leaves out (2); a check's reads cannot be sorted,
/// or its run hung or broke (5); a program was not watched, or a check's tool is not available (3); else 0. A failed
/// run alone is 0: its tests failed, but it ran to its end, so what it read was seen.
pub fn learn_exit(outcomes: &[LearnOutcome]) -> ExitStatus {
    let any_verdict =
        |vs: &[R]| outcomes.iter().any(|o| matches!(o.report.verdict, Verdict::Receipt(v) if vs.contains(&v)));
    if outcomes.is_empty() || outcomes.iter().any(|o| !o.left_out.is_empty()) {
        return ExitStatus::Usage;
    }
    if outcomes.iter().any(|o| o.read_error.is_some()) || any_verdict(&[R::Hung, R::Broken]) {
        return ExitStatus::Broke;
    }
    if outcomes.iter().any(|o| !o.unseen.is_empty()) || any_verdict(&[R::NotAvailable]) {
        return ExitStatus::NotAvailable;
    }
    ExitStatus::Proven
}

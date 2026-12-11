//! learn_report: the report of a `ccjin learn` answer, from each check's learning run.
use crate::report::{unseen_fix, Report};
use crate::seam::LearnOutcome;

/// Verb "learn": every outcome's left-out paths as problems, in order, and each outcome's check, its notes followed by
/// one per program not watched (with what to do about it, by whether its second learning run compiled again), then,
/// when its reads cannot be sorted, why it gets no `also` line.
pub(crate) fn learn_report(outcomes: &[LearnOutcome]) -> Report {
    let checks = outcomes
        .iter()
        .map(|o| {
            let mut report = o.report.clone();
            report.notes.extend(o.unseen.iter().map(|u| {
                let fix = unseen_fix(u, o.rebuilt);
                format!("{} was not watched, so what it read was not seen: {fix}", u.program.display())
            }));
            if let Some(e) = &o.read_error {
                report.notes.push(format!("its reads cannot be sorted, so it gets no also line: {e}"));
            }
            report
        })
        .collect();
    Report {
        verb: "learn",
        checks,
        problems: outcomes.iter().flat_map(|o| o.left_out.iter().cloned()).collect(),
        ..Report::default()
    }
}

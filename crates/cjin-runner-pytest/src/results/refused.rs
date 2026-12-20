use super::{early_with_rows, Reports};
use cjin_cases::{TestCase, TestKind};
use cjin_runner::RunError;

pub(crate) fn refused(cases: &[&TestCase], early: &Reports, refused: cjin_execution::Refused, stop: Option<&str>) -> RunError {
    if matches!(refused.error, RunError::Fatal(_)) {
        return refused.error;
    }
    let Some(mut result) = early_with_rows(cases, early, refused.kept_rows()) else {
        return refused.into_error();
    };
    if let (RunError::Pending { tree_changed: true, message, .. }, RunError::Partial(kept)) =
        (&refused.error, &mut result)
    {
        for run in kept.iter_mut().flatten().filter(|run| run.outcome == "fail") {
            run.why.clone_from(message);
        }
    }
    if let RunError::Partial(kept) = &mut result {
        for (slot, case) in kept.iter_mut().zip(cases) {
            if let TestKind::Pytest { node } = &case.kind {
                *slot = slot.take().map(|test| super::slow_row(test, node, stop));
            }
        }
    }
    result
}

#[cfg(test)]
#[path = "refused_tests.rs"]
mod tests;

use super::{early_with_rows, Reports};
use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError};

pub(crate) fn refused(cases: &[&TestCase], early: &Reports, refused: cjin_execution::Refused) -> RunError {
    if !refused.error.started || matches!(refused.error.ending, Ending::Fatal(_)) {
        return refused.into_error();
    }
    let Some(mut reported) = refused.launched.as_ref().and_then(|ran| early_with_rows(cases, early, ran, refused.inputs.clone())) else {
        return refused.into_error();
    };
    for slot in &mut reported.kept {
        *slot = slot.take().filter(|test| matches!(test.outcome.as_str(), "fail" | "error"));
    }
    if reported.kept.iter().all(Option::is_none) {
        return refused.into_error();
    }
    match &refused.error.ending {
        Ending::Bounded { .. } => refused.error.with_kept(reported.kept),
        Ending::Pending { unkept, fault, .. } if unkept.is_some() || fault.is_some() || !refused.error.faults.is_empty() => {
            refused.into_error().with_kept(reported.kept)
        }
        _ => reported,
    }
}

#[cfg(test)]
#[path = "refused_tests.rs"]
mod tests;

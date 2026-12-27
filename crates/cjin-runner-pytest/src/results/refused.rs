use super::{early_with_rows, Reports};
use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError};

pub(crate) fn refused(cases: &[&TestCase], early: &Reports, refused: cjin_execution::Refused) -> RunError {
    if matches!(refused.error.ending, Ending::Fatal(_)) {
        return refused.error;
    }
    early_with_rows(cases, early, refused.inputs.clone()).unwrap_or_else(|| refused.into_error())
}

#[cfg(test)]
#[path = "refused_tests.rs"]
mod tests;

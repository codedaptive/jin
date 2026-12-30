use super::Reports;
use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError, TestRun};

pub(crate) fn early_with_rows(cases: &[&TestCase], early: &Reports, launched: &TestRun, rows: Vec<cjin_rows::Row>) -> Option<RunError> {
    let RunError { ending: Ending::Partial, mut kept, .. } = super::early(cases, early, launched)? else { return None };
    for test in kept.iter_mut().flatten() {
        test.rows = rows.clone();
    }
    Some(RunError::from(Ending::Partial).with_kept(kept))
}

#[cfg(test)]
#[path = "early_with_rows_tests.rs"]
mod tests;

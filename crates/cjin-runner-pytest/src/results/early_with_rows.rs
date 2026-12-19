use super::Reports;
use cjin_cases::TestCase;
use cjin_runner::RunError;

pub(crate) fn early_with_rows(cases: &[&TestCase], early: &Reports, rows: Vec<cjin_rows::Row>) -> Option<RunError> {
    let RunError::Partial(mut kept) = super::early(cases, early)? else { return None };
    for test in kept.iter_mut().flatten() {
        test.rows = rows.clone();
    }
    Some(RunError::Partial(kept))
}

#[cfg(test)]
#[path = "early_with_rows_tests.rs"]
mod tests;

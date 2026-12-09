//! checks_answer: what `ccjin checks` answers from the checks crate's reading of the check files.
use super::check_report_from_check::check_report_from_check;
use super::refuse_problems::refuse_problems;
use super::SeamError;
use crate::report::CheckReport;

/// Any problem in `checked` (the check files' own, and what the caller added for receipt files and cover globs) is
/// the answer, every one in `checked`'s order; else one report per check, in its order. `installed` says whether a program can be found.
pub(crate) fn checks_answer(
    checked: &checks::Checked,
    installed: &dyn Fn(&str) -> bool,
) -> Result<Vec<CheckReport>, SeamError> {
    refuse_problems(checked)?;
    Ok(checked.checks.iter().map(|c| check_report_from_check(c, installed)).collect())
}

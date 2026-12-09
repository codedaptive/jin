//! refuse_problems: the refusal of check files that have problems (spec s9: exit 2 first).
use super::problem_from_checks::problem_from_checks;
use super::SeamError;

/// `Err(SeamError::Problems)` naming every problem in `checked`, in its order, when it has any; else `Ok(())`.
pub(super) fn refuse_problems(checked: &checks::Checked) -> Result<(), SeamError> {
    if checked.problems.is_empty() {
        return Ok(());
    }
    Err(SeamError::Problems(checked.problems.iter().map(problem_from_checks).collect()))
}

//! refuse_check_file_problems: reproduce's refusal of a folder whose check files have problems (spec s9: exit 2
//! first), asked before anything runs.
//! No sibling unit test: it runs git; integration::reproduce_verb_tests::reproduce_verb_refuses_check_file_problems
//! covers it.
use std::path::Path;

use super::declared_checks::declared_checks;
use super::problem_from_checks::problem_from_checks;
use super::SeamError;

/// `Err(SeamError::Problems)` when the folder's check files have problems, whether `declared_checks` refused them
/// itself or returned them in its declaration; `Ok(())` otherwise. Every other error of `declared_checks`, and no
/// check file, is `Ok(())` here: `reproduce_scope` answers for them after the run (with a note, but for no check file).
pub(super) fn refuse_check_file_problems(folder: &Path) -> Result<(), SeamError> {
    match declared_checks(folder) {
        Err(e @ SeamError::Problems(_)) => Err(e),
        Ok(d) if !d.checked.problems.is_empty() => {
            Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()))
        }
        _ => Ok(()),
    }
}

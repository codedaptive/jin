//! refuse_check_file_problems: reproduce's refusal of a folder whose check files have problems (spec s9: exit 2
//! first), asked before anything runs.
//! No sibling unit test: it runs git; integration::reproduce_verb_tests::reproduce_verb_refuses_check_file_problems
//! covers it.
use std::path::Path;

use super::declared_checks::declared_checks;
use super::refuse_problems::refuse_problems;
use super::SeamError;

/// Returns `Err(SeamError::Problems)` when the folder's check files have problems. That holds whether
/// `declared_checks` refused them or returned them in its declaration. Returns `Ok(())` when there is no check file,
/// and for every other error of `declared_checks`: `reproduce_scope` answers for those after the run.
pub(super) fn refuse_check_file_problems(folder: &Path) -> Result<(), SeamError> {
    match declared_checks(folder) {
        Err(e @ SeamError::Problems(_)) => Err(e),
        Ok(d) => refuse_problems(&d.checked),
        _ => Ok(()),
    }
}

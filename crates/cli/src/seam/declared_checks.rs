//! declared_checks: what the repository holding a folder declares, refused when a check file could not be
//! checked.
use super::declared::Declared;
use super::jj_missing::jj_missing;
use super::problem_from_checks::problem_from_checks;
use super::read_declared::read_declared;
use super::SeamError;
use std::path::Path;

/// `read_declared`, refused when its `unchecked` is not empty: status, show, run, learn, reproduce's key and init's
/// proposal (init keeping the top jin.toml does not call it) do not answer for a folder whose check files cannot all
/// be told apart, since every tracked check file is read (spec s4:115). With something unchecked, the first refusal
/// that applies wins (spec s9: 2 first): `SeamError::Problems` (exit 2) when the check files read have problems; else
/// `SeamError::NotAvailable` jj when the repository top is a jj folder whose jj is missing (`jj_missing`): such a
/// folder cannot be read because jj is not installed, which is not available, exit 3, while a jj that runs and fails
/// is 5 (spec s9:317); else `SeamError::Unreadable` with those problems (could not finish, exit 5). With nothing
/// unchecked it returns the declaration as read, its problems included, for the caller to check. `ccjin checks`
/// calls `read_declared` and lists them.
pub(crate) fn declared_checks(folder: &Path) -> Result<Declared, SeamError> {
    let d = read_declared(folder)?;
    if d.unchecked.is_empty() {
        return Ok(d);
    }
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    if jj_missing(&d.top) {
        return Err(SeamError::NotAvailable { tool: "jj".into() });
    }
    Err(SeamError::Unreadable(d.unchecked.iter().map(problem_from_checks).collect()))
}

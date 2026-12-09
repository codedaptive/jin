//! declared_checks: what the repository holding a folder declares, refused when some check file could not be checked.
use super::declared::Declared;
use super::problem_from_checks::problem_from_checks;
use super::read_declared::read_declared;
use super::SeamError;
use std::path::Path;

/// `read_declared`, refused when its `unchecked` is not empty: status, show, run, learn, init and reproduce's key do
/// not answer for a folder whose check files cannot all be told apart (spec s9: a check file ccjin could not check is
/// never passed). The refusal is `SeamError::NotAvailable` jj when the repository top holds `.jj` and jj is not
/// installed, since a missing tool is its own exit; else `SeamError::Unreadable` with those problems (could not
/// finish, exit 5). Only `ccjin checks` answers then, listing them (it calls `read_declared`).
pub(crate) fn declared_checks(folder: &Path) -> Result<Declared, SeamError> {
    let d = read_declared(folder)?;
    if d.unchecked.is_empty() {
        return Ok(d);
    }
    if d.top.join(".jj").is_dir() && procio::which("jj").is_none() {
        return Err(SeamError::NotAvailable { tool: "jj".into() });
    }
    Err(SeamError::Unreadable(d.unchecked.iter().map(problem_from_checks).collect()))
}

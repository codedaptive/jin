//! left_out_only: the left-out paths of a listing of absent paths, or why the listing stopped `ccjin run` (spec s8,
//! s9).
use super::SeamError;
use runners::Absence;

/// The paths of `absent` that the folder's sparse patterns leave out (`Absence::LeftOut`), in the given order; a
/// deleted path is not one of them. A listing error in a jj folder whose jj is missing (`jj_missing`) is
/// `SeamError::NotAvailable` jj, since a missing tool means the run could not finish; any other listing error is
/// `SeamError::Broke`.
pub(crate) fn left_out_only(
    absent: Result<Vec<(String, Absence)>, String>,
    jj_missing: bool,
) -> Result<Vec<String>, SeamError> {
    match absent {
        Ok(paths) => {
            Ok(paths.into_iter().filter(|(_, absence)| *absence == Absence::LeftOut).map(|(path, _)| path).collect())
        }
        Err(_) if jj_missing => Err(SeamError::NotAvailable { tool: "jj".into() }),
        Err(e) => Err(SeamError::Broke(format!("the paths this folder leaves out cannot be listed: {e}"))),
    }
}

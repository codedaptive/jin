//! left_out_paths: the paths the folder's sparse patterns leave out, for `ccjin run`'s refusal (spec s8).
//!
//! It starts git and jj, so it has no sibling unit test; seam/wired_run_tests.rs and
//! integration/select_by_cover_verb_tests.rs prove it.
use super::SeamError;
use runners::Absence;
use std::path::Path;

/// The paths of `runners::absent_paths` for the folder at `top` that its sparse patterns leave out
/// (`Absence::LeftOut`), in that order. A deleted path is not one of them. A `.jj` folder where jj cannot run is
/// `SeamError::Broke`.
pub(crate) fn left_out_paths(top: &Path) -> Result<Vec<String>, SeamError> {
    let absent = runners::absent_paths(top)
        .map_err(|e| SeamError::Broke(format!("the paths this folder leaves out cannot be listed: {e}")))?;
    Ok(absent.into_iter().filter(|(_, absence)| *absence == Absence::LeftOut).map(|(path, _)| path).collect())
}

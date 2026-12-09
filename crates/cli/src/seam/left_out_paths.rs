//! left_out_paths: the paths the folder's sparse patterns leave out, for `ccjin run`'s refusal (spec s8).
//!
//! It starts git and jj, so it has no sibling unit test; what it decides is left_out_only's, tested in
//! left_out_only_tests.rs.
use super::jj_missing::jj_missing;
use super::left_out_only::left_out_only;
use super::SeamError;
use std::path::Path;

/// The paths of `runners::absent_paths` for the folder at `top` that its sparse patterns leave out, in that order;
/// a deleted path is not one of them. When the listing fails, a jj folder at `top` whose jj is missing
/// (`jj_missing`) is `SeamError::NotAvailable` jj; else it is `SeamError::Broke`.
pub(crate) fn left_out_paths(top: &Path) -> Result<Vec<String>, SeamError> {
    left_out_only(runners::absent_paths(top), jj_missing(top))
}

//! absent_listing_failed: whether a folder read failed at listing the folder's absent paths, the one step a missing
//! jj breaks (spec s9: a jj folder whose jj is not installed cannot be read, exit 3; any other failed step is 5).

/// True when `error`, from `runners::read_folder_typed`, is of its absent-path listing: the error's kind says which
/// step failed. Its other steps (listing the folder's files or submodules, reading the index) run git alone, so a
/// failure there is never a missing jj.
pub(crate) fn absent_listing_failed(error: &runners::ReadError) -> bool {
    error.kind == runners::ReadErrorKind::AbsentListing
}

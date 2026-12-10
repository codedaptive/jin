//! absent_listing_failed: whether a folder read failed at listing the folder's absent paths, the first step that
//! asks jj (spec s9: a jj folder whose jj is not installed cannot be read, exit 3; any other failed step is 5).

/// True when `error`, from `runners::read_folder_typed`, is of its absent-path listing: the error's kind says which
/// step failed. The absent-path listing is the first step of the read that asks jj, so in a jj folder whose jj is
/// missing the read fails there first.
pub(crate) fn absent_listing_failed(error: &runners::ReadError) -> bool {
    error.kind == runners::ReadErrorKind::AbsentListing
}

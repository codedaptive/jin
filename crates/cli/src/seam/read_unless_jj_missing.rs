//! read_unless_jj_missing: a folder read, or the missing jj that stopped it (spec s9: a missing tool is exit 3).
use super::absent_listing_failed::absent_listing_failed;
use super::jj_missing::jj_missing;
use super::SeamError;
use std::path::Path;

/// Runs `read`, a read of the folder at `top` (`runners::read_folder_typed` or one like it), once.
/// `Err(SeamError::NotAvailable { tool: "jj" })` when it failed at listing its absent paths (`absent_listing_failed`)
/// and `top` is a jj folder whose jj is missing (`jj_missing`): the verb answers exit 3 (spec s9). Else `Ok` of the
/// read's result, a failure given as its error's text.
pub(super) fn read_unless_jj_missing<T>(
    top: &Path,
    read: impl Fn(&Path) -> Result<T, runners::ReadError>,
) -> Result<Result<T, String>, SeamError> {
    match read(top) {
        Err(error) if absent_listing_failed(&error) && jj_missing(top) => {
            Err(SeamError::NotAvailable { tool: "jj".into() })
        }
        read => Ok(read.map_err(|error| error.text)),
    }
}

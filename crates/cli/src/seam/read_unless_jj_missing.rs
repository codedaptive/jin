//! read_unless_jj_missing: a folder read, or the missing jj that stopped it (spec s9: a missing tool is exit 3).
use super::absent_listing_failed::absent_listing_failed;
use super::jj_missing::jj_missing;
use super::SeamError;
use std::path::Path;

/// `Err(SeamError::NotAvailable { tool: "jj" })` when `read`, a read of the folder at `top`, failed at listing its
/// absent paths (`absent_listing_failed`) and `top` is a jj folder whose jj is missing (`jj_missing`): the verb
/// answers exit 3 (spec s9). Else `Ok(read)`, unchanged, failed or not.
pub(super) fn read_unless_jj_missing<T>(top: &Path, read: Result<T, String>) -> Result<Result<T, String>, SeamError> {
    match &read {
        Err(why) if absent_listing_failed(why) && jj_missing(top) => Err(SeamError::NotAvailable { tool: "jj".into() }),
        _ => Ok(read),
    }
}

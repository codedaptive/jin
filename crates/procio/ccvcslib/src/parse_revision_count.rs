//! `parse_revision_count`: a `rev-list --count` answer read as a number.

use super::VcsError;

/// `text` trimmed, then ASCII decimal digits only (no sign, which `u64::from_str` would accept) that fit a `u64`;
/// anything else, blank included, is Failed.
pub(crate) fn parse_revision_count(text: &str) -> Result<u64, VcsError> {
    let count = text.trim();
    if count.is_empty() || !count.bytes().all(|c| c.is_ascii_digit()) {
        return Err(VcsError::Failed(format!("not a revision count: {count:?}").into()));
    }
    count.parse().map_err(|_| VcsError::Failed(format!("revision count out of range: {count}").into()))
}

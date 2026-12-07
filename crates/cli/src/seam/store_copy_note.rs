//! store_copy_note: the note `ccjin status` gives for a store copy that is not a receipt (spec s8, `ccjin status`).
use receipts::ReceiptFileError;

/// "store copy of receipt `id` is not a receipt: `error`", with " (as of the last index build)" when
/// `at_index_build`. Two wordings because status does not re-read a copy refused when the index was built: that
/// note stands on the index build's reading, so it says as of when. A copy found bad when status reads it was read
/// this call and needs no date.
pub(crate) fn store_copy_note(id: &str, error: &ReceiptFileError, at_index_build: bool) -> String {
    let when = if at_index_build { " (as of the last index build)" } else { "" };
    format!("store copy of receipt {id} is not a receipt: {error}{when}")
}

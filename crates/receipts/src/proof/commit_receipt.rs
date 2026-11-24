use crate::receipt::Receipt;

/// One receipt a commit holds, with the bytes it was read from: a reach run's base receipt is parsed from exactly
/// those bytes (`base_receipt_at_narrowed`), so its `id` still matches its text.
#[derive(Clone, Debug)]
pub(crate) struct CommitReceipt {
    pub(crate) receipt: Receipt,
    pub(crate) bytes: Vec<u8>,
}

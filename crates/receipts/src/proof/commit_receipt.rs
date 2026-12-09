use crate::receipt::Receipt;

/// One receipt a commit holds, with `id`, the blob id of its file in the commit: a reach run's base receipt is parsed
/// from the bytes git stores under that id (`base_receipt_at_narrowed`), so the receipt's own `id` still matches its text.
/// `replaces` is the receipt ids its text names in `replaces` (spec s7), which `Receipt` does not hold.
#[derive(Clone, Debug)]
pub(crate) struct CommitReceipt {
    pub(crate) receipt: Receipt,
    pub(crate) id: String,
    pub(crate) replaces: Vec<String>,
}

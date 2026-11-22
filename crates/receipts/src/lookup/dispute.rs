use crate::receipt::Receipt;

/// Receipts that match one key and disagree (spec s9, `disputed`): in the directory, at least one `proven` and at
/// least one `failed`, on any platforms. Made by `dispute_for_key` and carried in `Standing`; the tests it names
/// come from `disputed_tests`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dispute {
    /// The `proven` and `failed` receipts in the directory, on every platform, oldest first (`started_order`).
    pub receipts: Vec<Receipt>,
}

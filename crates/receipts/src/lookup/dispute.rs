use crate::receipt::Receipt;

/// Receipts that match one key and disagree (spec s9, `disputed`): in the directory, at least one pass (`proven` or
/// `flaky`) and at least one `failed` from the same platform. A pass on one platform beside a failure on another is
/// not a dispute.
/// Made by `dispute_among` (through `dispute_for_check` and `standing_for_key`) and carried in
/// `Standing`; the tests it names come from `disputed_tests`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dispute {
    /// The `proven`, `flaky` and `failed` receipts in the directory of every platform that disputes, oldest first
    /// (`started_order`).
    pub receipts: Vec<Receipt>,
}

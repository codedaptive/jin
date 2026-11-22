use crate::key::ReceiptKey;
use crate::receipt::Receipt;

/// One check at a commit (spec s12): the key its receipt answers for there, and the receipt that governs that key
/// among the commit's own receipts (for a check marked `signed`, among its validly signed receipts); `None` is
/// unproven. The verdict is the receipt's `outcome.verdict`.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckProof {
    /// The check's id.
    pub check: String,
    pub key: ReceiptKey,
    pub receipt: Option<Receipt>,
}

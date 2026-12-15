use crate::Receipt;

/// Evidence indexed by content and by the code it covers.
/// The start of the message `save_receipt` refuses a receipt with: one of its results is disputed by a failure or an
/// error of the same code, or a receipt below it no longer holds.
pub const REFUSED_RECEIPT: &str = "refused: ";

pub trait Receipts {
    /// Return the content id without replacing or reordering an existing receipt. Checked in the same transaction as
    /// the save: Err starting with `REFUSED_RECEIPT` when a result it holds has a failure or an error recorded beside
    /// it under the same registration (and not forgotten), or when a receipt below it is no longer stored.
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String>;
    /// The receipt with this id, if stored and not removed.
    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String>;
    /// The newest receipt for exactly this node, level and code hash.
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String>;
    /// The newest receipt saved for this node and level, whatever code it covers.
    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String>;
}

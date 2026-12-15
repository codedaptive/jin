use crate::Receipt;

/// Evidence indexed by content and by the code it covers.
pub trait Receipts {
    /// Return the content id without replacing or reordering an existing receipt.
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String>;
    /// The receipt with this id, if stored.
    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String>;
    /// The newest receipt for exactly this node, level and code hash.
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String>;
    /// The newest receipt saved for this node and level, whatever code it covers.
    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String>;
}

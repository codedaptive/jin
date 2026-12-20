use crate::{CallerEnv, Receipt};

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
    /// The file states and declared outside hashes of the newest receipt saved for this node and level, and nothing
    /// else of it: what deciding whether a node is touched reads.
    fn latest_states(&self, node: &str, level: &str) -> Result<Option<States>, String> {
        Ok(self.latest_receipt(node, level)?.map(|r| States { files: r.files, outside: r.outside }))
    }
    fn save_receipt_with_caller_env(&self, receipt: &Receipt, _env: &CallerEnv) -> Result<String, String> {
        self.save_receipt(receipt)
    }
    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        Ok(self.receipt(id)?.map(|_| CallerEnv::new()))
    }
    fn save_receipt_with_config(&self, _receipt: &Receipt, _env: &CallerEnv, _config_digest: &str) -> Result<String, String> {
        Err("save_receipt_with_config: this store does not keep a config digest".into())
    }
    fn config_digest_of_receipt(&self, _id: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
}

/// A receipt's file states (path to state) and declared outside hashes (path to hash).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct States {
    pub files: std::collections::BTreeMap<String, String>,
    pub outside: std::collections::BTreeMap<String, String>,
}

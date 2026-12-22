use crate::{CallerEnv, Receipt};

/// Evidence indexed by content and by the code it covers.
/// The start of the message `save_receipt` refuses a receipt with: one of its results is disputed by a failure or an
/// error of the same code, or a receipt below it no longer holds.
pub const REFUSED_RECEIPT: &str = "refused: ";

pub trait Receipts {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String>;
    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String>;
    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String>;
    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String>;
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

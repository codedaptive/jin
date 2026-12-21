use crate::{CallerEnv, Receipt};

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
    fn save_receipt_with_commit(
        &self, _receipt: &Receipt, _env: &CallerEnv, _config: Option<&str>, _commit: Option<&str>,
    ) -> Result<String, String> {
        Err("save_receipt_with_commit: this store does not keep a receipt's commit".into())
    }
    fn receipt_commits_of(&self, _node: &str, _level: &str) -> Result<Vec<(String, Option<String>)>, String> {
        Err("receipt_commits_of: this store does not keep a receipt's commit".into())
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

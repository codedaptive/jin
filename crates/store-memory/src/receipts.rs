use super::Memory;
use cjin_store::{CallerEnv, Receipt, Receipts};

impl Receipts for Memory {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.save_receipt_entry(receipt, None, None)
    }

    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.save_receipt_entry(receipt, Some(env), None)
    }

    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.save_receipt_entry(receipt, Some(env), Some(config_digest))
    }

    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        self.read_config_digest(id)
    }

    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.read_caller_env(id)
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.receipt_by_id(id)
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.newest_receipt("receipt_for", |r| r.node == node && r.level == level && r.code == code)
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        self.newest_receipt("latest_receipt", |r| r.node == node && r.level == level)
    }
}

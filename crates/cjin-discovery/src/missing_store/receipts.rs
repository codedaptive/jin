use super::MissingStore;
use cjin_store::{CallerEnv, Receipt, Receipts, States};

impl Receipts for MissingStore<'_> {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.write(String::new(), |s| s.save_receipt(receipt))
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        Ok(self.read(|s| s.receipt(id)))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        Ok(self.read(|s| s.receipt_for(node, level, code)))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        Ok(self.read(|s| s.latest_receipt(node, level)))
    }

    fn latest_states(&self, node: &str, level: &str) -> Result<Option<States>, String> {
        Ok(self.read(|s| s.latest_states(node, level)))
    }

    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.write(String::new(), |s| s.save_receipt_with_caller_env(receipt, env))
    }

    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.write(String::new(), |s| s.save_receipt_with_config(receipt, env, config_digest))
    }

    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.read(|s| s.config_digest_of_receipt(id)))
    }

    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        Ok(self.read(|s| s.caller_env_of_receipt(id)))
    }
}

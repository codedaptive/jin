use super::predicates::{all_eq, eq};
use super::Database;
use ccsrv_db::text_of;
use cjin_store::{CallerEnv, Receipt, Receipts, States};

impl Receipts for Database {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.refuse_read_only("save_receipt")?;
        self.save_receipt_rows(receipt, None, None)
    }

    fn save_receipt_with_caller_env(&self, receipt: &Receipt, env: &CallerEnv) -> Result<String, String> {
        self.refuse_read_only("save_receipt_with_caller_env")?;
        self.save_receipt_rows(receipt, Some(env), None)
    }

    fn save_receipt_with_config(&self, receipt: &Receipt, env: &CallerEnv, config_digest: &str) -> Result<String, String> {
        self.refuse_read_only("save_receipt_with_config")?;
        self.save_receipt_rows(receipt, Some(env), Some(config_digest))
    }

    fn config_digest_of_receipt(&self, id: &str) -> Result<Option<String>, String> {
        self.read_config_digest(id)
    }

    fn caller_env_of_receipt(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        self.read_caller_env(id)
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt("receipt", eq("receipts", "id", id))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt("receipt_for", all_eq("receipts", &[("node", node), ("level", level), ("code", code)]))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        match self.latest_state_row("latest_receipt", node, level)?.as_ref() {
            Some(row) => self.receipt(&text_of(row, "id")),
            None => Ok(None),
        }
    }

    fn latest_states(&self, node: &str, level: &str) -> Result<Option<States>, String> {
        Ok(self.latest_state_row("latest_states", node, level)?.as_ref().and_then(super::decode_states::decode_states))
    }
}

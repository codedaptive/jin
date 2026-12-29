use super::lookup_receipt::lookup_receipt;
use crate::calls::readable_call::TypedRow;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::predicates::eq;
use crate::Database;
use cjin_store::{CallerEnv, Receipt, Receipts};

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
        Ok(self.read_receipt("receipt", eq("receipts", "id", id))?.map(|(receipt, ..)| receipt))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        Ok(self.read_selected_receipt("receipt_for", |store, unread| {
            lookup_receipt(store, "receipts", &[("node", node), ("level", level), ("code", code)], unread)
        })?.map(|(receipt, ..)| receipt))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        let Some(row) = self.latest_state_row("latest_receipt", node, level)? else { return Ok(None) };
        match row.text_in("id", "file states") {
            Ok(id) => self.receipt(id),
            Err(reason) => {
                self.meet(vec![unread_receipt(&row, "id", &reason)]);
                Ok(None)
            }
        }
    }
}

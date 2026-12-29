use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, MISSING};
use crate::support::predicates::eq;
use crate::Database;

impl Database {
    pub(super) fn read_config_digest(&self, id: &str) -> Result<Option<String>, String> {
        let Some((receipt, _, Some(row))) = self.read_receipt("config_digest_of_receipt", eq("receipts", "id", id))? else {
            return Ok(None);
        };
        match row.text_in("value", "value") {
            Ok(value) => Ok(Some(value.to_owned())),
            Err(reason) => {
                let key = vec![row.get("receipt").cloned(), row.get("name").cloned()];
                self.meet(vec![unread_stored("receipt_caller_env", key, &receipt.node, MISSING, &reason)]);
                Ok(None)
            }
        }
    }
}

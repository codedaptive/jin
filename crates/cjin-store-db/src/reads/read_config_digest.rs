use crate::support::predicates::eq;
use crate::Database;

impl Database {
    pub(super) fn read_config_digest(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.read_receipt("config_digest_of_receipt", eq("receipts", "id", id))?
            .and_then(|(_, _, config)| config))
    }
}

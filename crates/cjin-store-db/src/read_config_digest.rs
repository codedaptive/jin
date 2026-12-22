use super::{predicates::all_eq, Database, CALLER_ENV, CONFIG_DIGEST};
use ccsrv_db::{text_of, Db};
use cjin_store::Receipts;

impl Database {
    pub(super) fn read_config_digest(&self, id: &str) -> Result<Option<String>, String> {
        let call = "config_digest_of_receipt";
        self.check(call, std::time::Instant::now())?;
        if self.receipt(id)?.is_none() || self.1 < CALLER_ENV {
            return Ok(None);
        }
        self.read(call, |store| {
            let which = all_eq("receipt_caller_env", &[("receipt", id), ("name", CONFIG_DIGEST)]);
            let rows = store.query("receipt_caller_env", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
            Ok(rows.first().map(|row| text_of(row, "value")))
        }).map_err(|e| self.failure(call, e))
    }
}

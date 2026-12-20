use super::{predicates::eq, Database, CALLER_ENV};
use ccsrv_db::{persistence_kit::StoragePredicate, text_of, Db};
use cjin_rows::{Row, ENV};
use cjin_store::{caller_env, CallerEnv, Receipts};

impl Database {
    pub(super) fn read_caller_env(&self, id: &str) -> Result<Option<CallerEnv>, String> {
        let call = "caller_env_of_receipt";
        self.check(call, std::time::Instant::now())?;
        if self.receipt(id)?.is_none() {
            return Ok(None);
        }
        if self.1 < CALLER_ENV {
            return Ok(Some(CallerEnv::new()));
        }
        let stored = self.read(call, |store| {
            let which = StoragePredicate::And(vec![
                eq("receipt_caller_env", "receipt", id), super::not_config_digest::not_config_digest(),
            ]);
            store.query("receipt_caller_env", Some(&which), &[], None, None).map_err(Db::kit)
        }).map_err(|e| self.failure(call, e))?;
        let rows: Vec<_> = stored.iter().map(|row| Row {
            kind: ENV.into(),
            name: text_of(row, "name"),
            hash: text_of(row, "value"),
        }).collect();
        Ok(Some(caller_env(&rows)))
    }
}

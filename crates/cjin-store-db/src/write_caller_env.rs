use super::predicates::{eq, values};
use super::CONFIG_DIGEST;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_store::{CallerEnv, CallerEnvValue, UNSET};

pub(super) fn write_caller_env(store: &dyn RowStore, id: &str, env: &CallerEnv) -> Result<(), DbError> {
    store.delete("receipt_caller_env", &StoragePredicate::And(vec![
        eq("receipt_caller_env", "receipt", id),
        StoragePredicate::Neq(Column::new("receipt_caller_env", "name"), TypedValue::Text(CONFIG_DIGEST.into())),
    ])).map_err(Db::kit)?;
    for (name, value) in env {
        let hash = match value {
            CallerEnvValue::Unset => UNSET,
            CallerEnvValue::Digest(digest) => digest.as_str(),
        };
        let row = values(&[("receipt", id), ("name", name), ("value", hash)], &[]);
        store.insert("receipt_caller_env", row).map_err(Db::kit)?;
    }
    Ok(())
}

use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use crate::opening::schema_versions::CONFIG_DIGEST;
use crate::support::predicates::keys;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};

const TABLE: &str = "receipt_caller_env";

pub(crate) fn normalize_caller_env(store: &dyn RowStore, rows: &mut [StorageRow], writable: bool, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    for row in rows {
        let (Some(receipt @ TypedValue::Text(_)), Some(TypedValue::Text(name))) = (row.get("receipt"), row.get("name")) else {
            continue;
        };
        if name == CONFIG_DIGEST {
            continue;
        }
        let (receipt, name) = (receipt.clone(), name.clone());
        let Some(hash) = super::read_caller_env::blob_digest(row.get("value")) else { continue };
        row.values.insert("value".into(), hash);
        let meaning = if writable {
            store.upsert(TABLE, row.values.clone(), &keys(&["receipt", "name"])).map_err(Db::kit)?;
            "its value is replaced by its digest."
        } else {
            LEFT_AS_IT_IS
        };
        let identity = vec![Some(receipt), Some(TypedValue::Text(name.clone()))];
        unread.push(unread_stored(TABLE, identity, &name, meaning, "its value is not text"));
    }
    Ok(())
}

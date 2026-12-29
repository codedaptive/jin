use super::receipt_of::receipt_of;
use super::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::predicates::eq;
use crate::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause, StoragePredicate, StorageRow};
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::Receipt;

type StoredReceipt = (Receipt, Vec<Row>, Option<StorageRow>);

impl Database {
    pub(super) fn read_receipt(&self, call: &str, which: StoragePredicate) -> Result<Option<StoredReceipt>, String> {
        let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
        let mut unread = vec![];
        let found = self.read(call, |store| {
            let which = standing(store, "receipts", "id", which, &mut unread)?;
            let rows = store.query("receipts", Some(&which), &order, Some(1), None).map_err(Db::kit)?;
            let Some(row) = rows.first() else { return Ok(None) };
            let mut missing = |reason: String| {
                unread.push(unread_receipt(row, "id", &reason));
                Ok(None)
            };
            let id = match row.text_in("id", "id") {
                Ok(id) => id,
                Err(reason) => return missing(reason),
            };
            let state = eq("receipt_states", "id", id);
            let states = store.query("receipt_states", Some(&state), &[], Some(1), None).map_err(Db::kit)?;
            let metadata = eq("receipt_caller_env", "receipt", id);
            let stored = store.query("receipt_caller_env", Some(&metadata), &[], None, None).map_err(Db::kit)?;
            let receipt = states.first().ok_or_else(|| "it has no file states".to_owned()).and_then(|state| receipt_of(row, state));
            match (receipt, Self::read_receipt_metadata(stored)) {
                (Ok(receipt), Ok((env, config))) => Ok(Some((receipt, env, config))),
                (receipt, metadata) => missing([receipt.err(), metadata.err()].into_iter().flatten().collect::<Vec<_>>().join("; ")),
            }
        });
        self.meet(unread);
        found.map_err(|e| self.failure(call, e))
    }
}

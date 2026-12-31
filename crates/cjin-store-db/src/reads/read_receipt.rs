use super::newest_readable::newest_readable;
use super::non_text::non_text;
use super::normalize_caller_env::normalize_caller_env;
use super::receipt_of::receipt_of;
use super::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::predicates::{all_eq, eq};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError, OpenMode};
use cjin_rows::Row;
use cjin_store::Receipt;

type StoredReceipt = (Receipt, Vec<Row>, Option<String>);

impl Database {
    pub(super) fn read_receipt(&self, call: &str, which: StoragePredicate) -> Result<Option<StoredReceipt>, String> {
        self.read_selected_receipt(call, |store, unread| select_by_id(store, which.clone(), unread))
    }

    pub(super) fn read_selected_receipt(
        &self, call: &str, select: impl Fn(&dyn RowStore, &mut Vec<Unmet>) -> Result<Option<StorageRow>, DbError>,
    ) -> Result<Option<StoredReceipt>, String> {
        self.read_with_metadata(call, None, select)
    }

    pub(super) fn read_with_metadata(
        &self, call: &str, orphan: Option<&str>,
        select: impl Fn(&dyn RowStore, &mut Vec<Unmet>) -> Result<Option<StorageRow>, DbError>,
    ) -> Result<Option<StoredReceipt>, String> {
        let mut unread = Vec::new();
        let mut load = |store: &dyn RowStore, writable: bool, env: &mut Vec<Unmet>| {
            let row = select(store, &mut unread)?;
            let Some(id) = receipt_id(row.as_ref(), orphan, &mut unread) else { return Ok(None) };
            let metadata = eq("receipt_caller_env", "receipt", id);
            let mut stored = store.query("receipt_caller_env", Some(&metadata), &[], None, None).map_err(Db::kit)?;
            normalize_caller_env(store, &mut stored, writable, env)?;
            let Some(row) = &row else { return Ok(None) };
            if !writable && self.4 == OpenMode::Write && !env.is_empty() {
                return Ok(None);
            }
            decode(store, row, id, stored, &mut unread)
        };
        let mut env = Vec::new();
        let mut found = self.read(call, |store| load(store, false, &mut env));
        if found.is_ok() && self.4 == OpenMode::Write && !env.is_empty() {
            env.clear();
            found = self.write(call, |store| load(store, true, &mut env));
        }
        if found.is_ok() {
            unread.extend(env);
        }
        self.meet(unread);
        found.map_err(|e| self.failure(call, e))
    }
}

pub(super) fn select_by_id(
    store: &dyn RowStore, which: StoragePredicate, unread: &mut Vec<Unmet>,
) -> Result<Option<StorageRow>, DbError> {
    let which = standing(store, "receipts", "id", which, unread)?;
    newest_readable(store, "receipts", Some(&which), unread)
}

fn receipt_id<'a>(row: Option<&'a StorageRow>, orphan: Option<&'a str>, unread: &mut Vec<Unmet>) -> Option<&'a str> {
    let Some(row) = row else { return orphan };
    match row.text_in("id", "id") {
        Ok(id) => Some(id),
        Err(reason) => {
            unread.push(unread_receipt(row, "id", &reason));
            None
        }
    }
}

fn decode(
    store: &dyn RowStore, row: &StorageRow, id: &str, stored: Vec<StorageRow>, unread: &mut Vec<Unmet>,
) -> Result<Option<StoredReceipt>, DbError> {
    let state = eq("receipt_states", "id", id);
    let states = store.query("receipt_states", Some(&state), &[], Some(1), None).map_err(Db::kit)?;
    let receipt = match states.first() {
        Some(state) => receipt_of(row, state),
        None => Err(absent_state_reason(store, row)?),
    };
    match (receipt, Database::read_receipt_metadata(stored)) {
        (Ok(receipt), Ok((env, config))) => Ok(Some((receipt, env, config))),
        (receipt, metadata) => {
            let reason = [receipt.err(), metadata.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
            unread.push(unread_receipt(row, "id", &reason));
            Ok(None)
        }
    }
}

fn absent_state_reason(store: &dyn RowStore, row: &StorageRow) -> Result<String, DbError> {
    if let (Ok(node), Ok(level)) = (row.text_in("node", "node"), row.text_in("level", "level")) {
        let which = StoragePredicate::And(vec![
            all_eq("receipt_states", &[("node", node), ("level", level)]),
            non_text("receipt_states", "id"),
        ]);
        let found = store.query_projected("receipt_states", &["id"], Some(&which), &[], Some(1), None).map_err(Db::kit)?;
        if let Some(reason) = found.first().and_then(|state| state.text_in("id", "id").err()) {
            return Ok(reason);
        }
    }
    Ok("it has no file states".to_owned())
}

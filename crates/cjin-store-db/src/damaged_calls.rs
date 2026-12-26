use super::newest_calls::newest_calls;
use super::readable_call::readable_call;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::DbError;
use std::collections::BTreeSet;

pub(super) fn damaged_calls(store: &dyn RowStore) -> Result<BTreeSet<String>, DbError> {
    Ok(newest_calls(store)?.iter().filter_map(|row| match row.get("id") {
        Some(TypedValue::Int(id)) if readable_call(row).is_none() => Some(id.to_string()),
        _ => None,
    }).collect())
}

use super::decode_rows::decode_rows;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};
use cjin_rows::Row;

pub(crate) fn decode_row_cell(row: &StorageRow, column: &str) -> Result<Vec<Row>, String> {
    match row.get(column) {
        Some(TypedValue::Blob(bytes)) => std::str::from_utf8(bytes).ok().and_then(|text| decode_rows(text).ok())
            .ok_or_else(|| "its rows cannot be read".to_string()),
        _ => row.text_in(column, "rows")
            .and_then(|text| decode_rows(text).map_err(|_| "its rows cannot be decoded".to_string())),
    }
}

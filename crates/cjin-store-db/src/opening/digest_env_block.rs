use crate::reads::{decode_row_cell::decode_row_cell, encode_rows::encode_rows};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue};
use ccsrv_db::DbError;
use cjin_rows::{env_digest, Row, ABSENT, ENV, UNSET};

pub(super) fn digest_env_block(
    row: &StorageRow, column: &str, normalize_absent: bool,
    on_rewrite: impl FnOnce(&[Row]) -> Result<(), DbError>,
) -> Result<Result<Option<TypedValue>, String>, DbError> {
    let mut rows = match decode_row_cell(row, column) {
        Ok(rows) => rows,
        Err(reason) => return Ok(Err(reason)),
    };
    let rewrites = |row: &Row| row.kind == ENV && (normalize_absent || row.hash != ABSENT);
    if !rows.iter().any(rewrites) {
        return Ok(Ok(None));
    }
    on_rewrite(&rows)?;
    for row in rows.iter_mut().filter(|row| rewrites(row)) {
        row.hash = if row.hash == ABSENT { UNSET.into() } else { env_digest(Some(row.hash.as_bytes())) };
    }
    let data = encode_rows(&rows).map_err(DbError::Backend)?;
    Ok(Ok(Some(match row.get(column) {
        Some(TypedValue::Blob(_)) => TypedValue::Blob(data.into_bytes()),
        _ => TypedValue::Text(data),
    })))
}

#[cfg(test)]
#[path = "digest_env_block_tests.rs"]
mod tests;

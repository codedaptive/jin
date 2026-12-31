use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::Row;

pub(super) fn legacy_rows(store: &dyn RowStore) -> Result<Vec<Row>, DbError> {
    let mut blocks = store.query("input_blocks", None, &[], None, None).map_err(Db::kit)?;
    blocks.sort_unstable_by_key(|block| int_of(block, "id"));
    let mut rows = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if usize::try_from(int_of(block, "id")) != Ok(index) {
            break;
        }
        let Ok(decoded) = super::decode_rows(&text_of(block, "data")) else { break };
        rows.extend(decoded);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "legacy_rows_tests.rs"]
mod tests;

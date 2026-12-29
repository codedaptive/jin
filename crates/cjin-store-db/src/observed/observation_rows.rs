use crate::support::among::among;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::HashMap;

pub(crate) fn observation_rows(
    store: &dyn RowStore, tests: &[&str],
) -> Result<HashMap<String, Vec<StorageRow>>, DbError> {
    let rows = store.query_projected(
        "observations", &["test", "key", "id", "time", "forgotten"],
        Some(&among("observations", "test", tests)), &[], None, None,
    ).map_err(Db::kit)?;
    let mut by_test = HashMap::new();
    for row in rows {
        by_test.entry(text_of(&row, "test")).or_insert_with(Vec::new).push(row);
    }
    Ok(by_test)
}

#[cfg(test)]
#[path = "observation_rows_tests.rs"]
mod tests;

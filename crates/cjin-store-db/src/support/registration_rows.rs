use crate::support::among::among;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeMap;

pub(super) fn registration_rows(
    store: &dyn RowStore, tests: &[&str],
) -> Result<BTreeMap<String, Vec<StorageRow>>, DbError> {
    let which = among("registrations", "test", tests);
    let rows = store.query_projected("registrations", &["test", "key", "time", "duration_ms"], Some(&which), &[], None, None);
    let mut grouped = BTreeMap::new();
    for row in rows.map_err(Db::kit)? {
        if let Some(Text(test)) = row.get("test") {
            grouped.entry(test.clone()).or_insert_with(Vec::new).push(row);
        }
    }
    Ok(grouped)
}

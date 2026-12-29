use crate::calls::readable_call::TypedRow;
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use std::collections::HashMap;

pub(crate) fn output_rows(store: &dyn RowStore, observations: &[StorageRow]) -> Result<HashMap<i64, StorageRow>, DbError> {
    let mut out = HashMap::new();
    for chunk in observations.chunks(CHUNK) {
        let serials: Vec<_> = chunk.iter().filter_map(|row| row.int_in("serial", "serial").ok()).collect();
        if serials.is_empty() { continue }
        let which = among_ints("outputs", "serial", &serials);
        let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
        out.extend(rows.into_iter().filter_map(|row| Some((row.int_in("serial", "serial").ok()?, row))));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "output_rows_tests.rs"]
mod tests;

use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{int_of, Db, DbError};
use std::collections::HashMap;

pub(crate) fn output_rows(store: &dyn RowStore, observations: &[StorageRow]) -> Result<HashMap<i64, StorageRow>, DbError> {
    let mut out = HashMap::new();
    for chunk in observations.chunks(CHUNK) {
        let which = among_ints("outputs", "serial", &chunk.iter().map(|row| int_of(row, "serial")).collect::<Vec<_>>());
        let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
        out.extend(rows.into_iter().map(|row| (int_of(&row, "serial"), row)));
    }
    Ok(out)
}

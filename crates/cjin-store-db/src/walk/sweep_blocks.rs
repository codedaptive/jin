use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, Db, DbError};

pub(super) fn sweep_blocks(store: &dyn RowStore, _after: &[String]) -> Result<Option<Vec<String>>, DbError> {
    let rows = store.query_projected("input_blocks", &["id"], None, &[], Some(CHUNK), None).map_err(Db::kit)?;
    let ids: Vec<_> = rows.iter().map(|row| int_of(row, "id")).collect();
    if !ids.is_empty() {
        store.delete("input_blocks", &among_ints("input_blocks", "id", &ids)).map_err(Db::kit)?;
    }
    Ok((ids.len() == CHUNK).then(Vec::new))
}

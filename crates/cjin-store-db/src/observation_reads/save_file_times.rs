use crate::calls::unmet::Unmet;
use crate::reads::next_serial::next_serial;
use crate::support::predicates::{new_id_since, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::FileTime;

pub(super) fn save_file_times(store: &dyn RowStore, files: &[FileTime<'_>], unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    if files.is_empty() { return Ok(()) }
    let first = next_serial(store, &["file_times"], unread)?;
    for (offset, time) in files.iter().enumerate() {
        let serial = i64::try_from(offset).ok().and_then(|n| first.checked_add(n))
            .ok_or_else(|| DbError::Backend("no file time serial remains".into()))?;
        let row = values(
            &[("id", &new_id_since(None)), ("source", time.source), ("file", time.file)],
            &[("serial", serial), ("duration_ms", time.duration_ms)],
        );
        store.insert("file_times", row).map_err(Db::kit)?;
    }
    Ok(())
}

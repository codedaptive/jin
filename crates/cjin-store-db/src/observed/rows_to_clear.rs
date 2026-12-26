use super::{decode::decode, sets_of::sets_of};
use crate::output_of::output_of;
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{text_of, DbError};
use cjin_store::{clearing, Observed};
use std::cell::RefCell;
use std::collections::HashSet;

impl Database {
    pub(crate) fn rows_to_clear(
        &self, store: &dyn RowStore, lost: bool, rows: Vec<StorageRow>,
    ) -> Result<Vec<StorageRow>, DbError> {
        let sets = Some(sets_of(store, &rows)?);
        let (decoded, mut rows): (Vec<_>, Vec<_>) = rows.into_iter().filter_map(|row| {
            let record = decode(&row, sets.as_ref()).ok()?;
            Some((record, row))
        }).unzip();
        let seen = Observed::Read(decoded);
        let failure = RefCell::new(None);
        let cleared = clearing(&seen, lost, |id| match output_of(store, id) {
            Ok(output) => output,
            Err(error) => {
                failure.borrow_mut().get_or_insert(error);
                Ok(None)
            }
        });
        if let Some(error) = failure.into_inner() {
            return Err(error);
        }
        let ids: HashSet<_> = cleared.map_err(DbError::Backend)?.into_iter().map(|r| r.id.as_str()).collect();
        rows.retain(|row| ids.contains(text_of(row, "id").as_str()));
        Ok(rows)
    }
}

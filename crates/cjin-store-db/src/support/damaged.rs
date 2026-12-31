use super::input_owners::InputOwners;
use super::set_cache::SetCache;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::DbError;

impl SetCache {
    pub(super) fn damaged(
        &mut self, store: &dyn RowStore, row: &StorageRow, swept: Option<&str>, reason: &str,
    ) -> Result<Unmet, DbError> {
        let position = row.int_in("position", "position").ok().and_then(|p| usize::try_from(p).ok());
        let name = if let Some(position) = position {
            self.rows.insert(position, None);
            self.owners.for_position(store, position, swept)?
        } else {
            InputOwners::FALLBACK
        };
        let identity = ["position", "kind", "name", "hash"].map(|column| row.get(column).cloned());
        Ok(unread_input("input_rows", identity.into(), name, reason))
    }
}

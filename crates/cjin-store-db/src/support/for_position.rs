use super::input_owners::InputOwners;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

impl InputOwners {
    pub(super) fn for_position<'a>(
        &'a mut self, store: &dyn RowStore, position: usize, swept: Option<&'a str>,
    ) -> Result<&'a str, DbError> {
        if self.positions.is_none() {
            self.positions = Some(Self::linked_positions(store, None)?);
        }
        Ok(self.positions.as_ref().and_then(|owners| owners.get(&position)).map(String::as_str)
            .or(swept).unwrap_or(Self::FALLBACK))
    }
}

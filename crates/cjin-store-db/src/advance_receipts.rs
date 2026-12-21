use super::prune_step::Walk;
use super::next_scope::next_scope;
use super::prune_receipts::prune_receipts;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

impl Walk {
    pub(super) fn advance_receipts(&mut self, store: &dyn RowStore, cursor: &[String]) -> Result<Option<Vec<String>>, DbError> {
        let after = match cursor {
            [phase, node, level] if phase == "receipts" => Some((node, level)),
            _ => None,
        };
        let Some((node, level)) = next_scope(store, after)? else { return Ok(Some(vec!["tests".into()])) };
        prune_receipts(store, &node, &level, &self.folders, &self.commits, &mut self.tally)?;
        Ok(Some(vec!["receipts".into(), node, level]))
    }
}

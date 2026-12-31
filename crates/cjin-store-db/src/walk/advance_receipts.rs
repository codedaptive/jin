use super::Walk;
use super::next_scope::next_scope;
use crate::pruning::prune_receipts::prune_receipts;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;

impl Walk {
    pub(super) fn advance_receipts(&mut self, store: &dyn RowStore, cursor: &[String]) -> Result<Option<Vec<String>>, DbError> {
        let after = match cursor {
            [phase, node, level] if phase == "receipts" => Some((node, level)),
            _ => None,
        };
        let Some((node, level)) = next_scope(store, after, &mut self.unread)? else {
            return self.advance_test(store, None, false);
        };
        prune_receipts(store, &node, &level, &self.holders, &mut self.tally, &mut self.unread)?;
        Ok(Some(vec!["receipts".into(), node, level]))
    }
}

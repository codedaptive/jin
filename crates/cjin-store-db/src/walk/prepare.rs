use super::Walk;
use crate::calls::open_holders::open_holders;
use crate::pruning::remove_deferred::remove_deferred;
use crate::opening::version_set::version_set;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::Prune;

impl Walk {
    pub(crate) fn prepare(&mut self, store: &dyn RowStore, request: &Prune) -> Result<(), DbError> {
        if self.current.is_empty() {
            for ((runner, root), tools) in &request.versions {
                if tools.is_empty() || runner.is_empty() || root.is_empty() {
                    continue;
                }
                self.current.insert((runner.clone(), root.clone()), version_set(store, runner, root, tools, &mut self.unread)?);
            }
        }
        self.holders.calls = open_holders(store, &self.hold_cutoff, &mut self.unread)?;
        remove_deferred(store, &self.holders, &mut self.tally, &mut self.unread)
    }
}

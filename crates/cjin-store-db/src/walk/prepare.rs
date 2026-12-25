use super::Walk;
use crate::open_holders::open_holders;
use crate::remove_deferred::remove_deferred;
use crate::version_set::version_set;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::Prune;

impl Walk {
    pub(crate) fn prepare(&mut self, store: &dyn RowStore, request: &Prune) -> Result<(), DbError> {
        if self.current.is_empty() {
            for (runner, tools) in &request.versions {
                self.current.insert(runner.clone(), version_set(store, runner, tools)?);
            }
        }
        self.holders.calls = open_holders(store, &self.hold_cutoff)?;
        remove_deferred(store, &self.holders, &mut self.tally)
    }
}

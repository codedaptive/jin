use super::prune_step::Walk;
use super::version_set::version_set;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::Prune;

impl Walk {
    pub(super) fn prepare(&mut self, store: &dyn RowStore, request: &Prune) -> Result<(), DbError> {
        if self.current.is_empty() {
            for (runner, tools) in &request.versions {
                self.current.insert(runner.clone(), version_set(store, runner, tools)?);
            }
        }
        Ok(())
    }
}

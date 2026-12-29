use ccsrv_db::DbError;
use crate::Database;
use cjin_store::Unusable;

impl Database {
    pub(super) fn write_failure(&self, call: &str, error: DbError) -> String {
        if !matches!(error, DbError::Busy(_)) {
            return self.failure(call, error);
        }
        match self.prune_held() {
            Ok(true) => self.3.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string(),
            Ok(false) => self.failure(call, error),
            Err(e) => self.failure(call, format!("{}: {e}", self.0.path.with_extension("prune-lock").display())),
        }
    }
}

use super::remove_call::remove_call;
use super::Database;

impl Database {
    pub(super) fn close_call_record(&self, id: i64) -> Result<(), String> {
        self.write("close_call", |store| remove_call(store, id)).map_err(|e| self.failure("close_call", e))
    }
}

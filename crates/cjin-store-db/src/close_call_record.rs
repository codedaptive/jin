use super::remove_call::remove_call;
use super::Database;

impl Database {
    pub(super) fn close_call_record(&self, id: i64, holder: Option<&cjin_store::Holder>) -> Result<(), String> {
        self.write("close_call", |store| {
            remove_call(store, id)?;
            if let Some(holder) = holder {
                super::record_holder::record_holder(store, holder)?;
            }
            Ok(())
        }).map_err(|e| self.failure("close_call", e))
    }
}

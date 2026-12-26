use super::damaged_calls::damaged_calls;
use super::newest_calls::newest_calls;
use super::readable_call::readable_call;
use super::Database;
use cjin_store::OpenCall;

impl Database {
    pub(super) fn unclosed_call_records(&self) -> Result<Vec<OpenCall>, String> {
        let mut unread = vec![];
        let calls = self.read("unclosed_calls", |store| {
            damaged_calls(store, &mut unread)?;
            Ok(newest_calls(store)?.iter().filter_map(|row| readable_call(row).ok()).collect())
        });
        self.meet(unread);
        calls.map_err(|e| self.failure("unclosed_calls", e))
    }
}

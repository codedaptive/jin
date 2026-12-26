use super::newest_calls::newest_calls;
use super::readable_call::readable_call;
use super::Database;
use cjin_store::OpenCall;

impl Database {
    pub(super) fn unclosed_call_records(&self) -> Result<Vec<OpenCall>, String> {
        self.read("unclosed_calls", |store| Ok(newest_calls(store)?.iter().filter_map(readable_call).collect()))
            .map_err(|e| self.failure("unclosed_calls", e))
    }
}

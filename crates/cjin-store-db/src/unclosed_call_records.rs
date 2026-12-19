use super::newest_calls::newest_calls;
use super::{Database, CALLS};
use ccsrv_db::{int_of, DbError};
use cjin_store::OpenCall;

impl Database {
    pub(super) fn unclosed_call_records(&self) -> Result<Vec<OpenCall>, String> {
        self.read("unclosed_calls", |store| {
            if self.1 < CALLS {
                return Ok(Vec::new());
            }
            newest_calls(store)?.iter().map(|row| {
                Ok(OpenCall {
                    id: int_of(row, "id"),
                    pid: u32::try_from(int_of(row, "pid")).map_err(|e| DbError::Backend(e.to_string()))?,
                    started_ms: int_of(row, "started_ms"),
                })
            }).collect()
        }).map_err(|e| self.failure("unclosed_calls", e))
    }
}

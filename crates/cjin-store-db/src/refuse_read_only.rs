use super::Database;
use cjin_store::ReadOnlyRefusal;

impl Database {
    pub(super) fn refuse_read_only(&self, call: &str) -> Result<(), String> {
        if self.4 != ccsrv_db::OpenMode::ReadOnly {
            return Ok(());
        }
        self.marked()?;
        Err(ReadOnlyRefusal::new(call).into())
    }
}

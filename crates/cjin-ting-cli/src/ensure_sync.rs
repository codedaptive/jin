use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;

impl CliTing {
    pub(crate) fn ensure_sync(&self, sync: &mut Option<Child>) -> Result<(), TingError> {
        if let Some(child) = sync {
            if child.try_wait().map_err(|e| TingError::Other(e.to_string()))?.is_none() {
                return Ok(());
            }
        }
        *sync = None;
        *sync = Some(self.start_sync()?);
        Ok(())
    }
}

use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;

impl CliTing {
    pub(crate) fn ensure_sync(&self, sync: &mut Option<(Child, cjin_runner::Family)>) -> Result<(), TingError> {
        if let Some((child, _)) = sync {
            if child.try_wait().map_err(|e| TingError::Other(e.to_string()))?.is_none() {
                return Ok(());
            }
        }
        *sync = Some(self.start_sync()?);
        Ok(())
    }
}

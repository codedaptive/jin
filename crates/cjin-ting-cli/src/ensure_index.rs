use crate::CliTing;
use cjin_ting::TingError;
use std::process::Child;

impl CliTing {
    pub(crate) fn ensure_index(&self, slot: &mut Option<Child>) -> Result<bool, TingError> {
        if let Some(child) = slot {
            if child.try_wait().map_err(|e| TingError::Other(e.to_string()))?.is_none() {
                return Ok(false);
            }
        }
        *slot = None;
        *slot = Some(self.start_index()?);
        Ok(true)
    }
}

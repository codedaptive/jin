use crate::{held::Held, CliTing};
use cjin_ting::TingError;

impl CliTing {
    pub(crate) fn ensure_sync(&self, sync: &mut Option<Held>) -> Result<(), TingError> {
        if let Some(held) = sync {
            if held.child.try_wait().map_err(|e| TingError::Other(e.to_string()))?.is_none() {
                return Ok(());
            }
        }
        *sync = Some(self.start_sync()?);
        Ok(())
    }
}

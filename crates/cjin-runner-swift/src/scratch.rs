use crate::Swift;
use std::path::PathBuf;

impl Swift<'_> {
    pub(crate) fn scratch(&self, root: &str) -> Result<PathBuf, String> {
        if let Some(fault) = &self.base_fault {
            return Err(fault.clone());
        }
        let path = self.builds.hold(root)?;
        if let Some(line) = self.builds.started(root) {
            self.note(&line);
        }
        Ok(path)
    }
}

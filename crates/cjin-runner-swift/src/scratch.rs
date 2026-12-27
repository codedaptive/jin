use crate::{Swift, shown};
use std::path::PathBuf;

impl Swift<'_> {
    pub(crate) fn scratch(&self, root: &str) -> Result<PathBuf, cjin_runner::StepFault> {
        if self.planning {
            return Err(format!("{}: Swift needs a working folder, and a call that writes nothing makes no folder. Next: cjin prove.", shown(root)).into());
        }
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

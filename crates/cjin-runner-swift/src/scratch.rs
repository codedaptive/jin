use crate::Swift;
use std::path::PathBuf;

impl Swift<'_> {
    pub(crate) fn scratch(&self, root: &str, end: Option<std::time::Instant>) -> Result<PathBuf, String> {
        let path = self.builds.hold(root, end)?;
        if let Some(line) = self.builds.unplaced() { self.note(line); }
        if let Some(line) = self.builds.started(root) {
            self.note(&line);
        }
        Ok(path)
    }
}

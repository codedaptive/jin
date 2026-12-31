use super::origin::{Origin, ORIGIN};
use std::{fs, io, path::Path};

impl Origin {
    pub(super) fn write(&self, folder: &Path) -> io::Result<()> {
        let text = format!("{}\n{}\n{}\n", self.commit, self.top.display(), self.target.display());
        fs::write(folder.join(ORIGIN), text)
    }
}

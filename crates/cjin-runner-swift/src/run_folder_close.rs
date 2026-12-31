use super::RunFolder;
use std::fs;

impl RunFolder {
    pub(crate) fn close(self) {
        let _ = fs::remove_dir_all(self.path);
        let _ = fs::remove_file(self.lock);
    }
}

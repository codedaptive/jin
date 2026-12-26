use crate::HeldLock;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub struct SiblingLock {
    pub(super) folder: PathBuf,
    pub(super) path: PathBuf,
    pub(super) held: Option<HeldLock>,
}

impl SiblingLock {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn path_for(folder: &Path) -> Option<PathBuf> {
        let mut name = folder.file_name()?.to_os_string();
        name.push(".cjin-lock");
        Some(folder.with_file_name(name))
    }
}

impl Drop for SiblingLock {
    fn drop(&mut self) {
        drop(self.held.take());
        if self.folder.symlink_metadata().is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

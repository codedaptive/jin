use crate::SiblingLock;
use std::path::{Path, PathBuf};

impl SiblingLock {
    pub(super) fn path_for(folder: &Path) -> Option<PathBuf> {
        let mut name = folder.file_name()?.to_os_string();
        name.push(".cjin-lock");
        Some(folder.with_file_name(name))
    }
}

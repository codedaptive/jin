use crate::{HeldLock, SiblingLock};
use std::{fs::File, path::Path};

impl SiblingLock {
    pub fn existing(folder: &Path) -> Option<SiblingLock> {
        let path = Self::path_for(folder)?;
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return None;
        }
        let file = File::options().read(true).write(true).open(&path).ok()?;
        let held = HeldLock::try_hold(file).ok()?;
        if !path.try_exists().is_ok_and(|exists| exists) {
            return None;
        }
        Some(Self { folder: folder.into(), path, held: Some(held) })
    }
}

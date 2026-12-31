use crate::{HeldLock, SiblingLock};
use std::{fs::File, io, path::Path};

impl SiblingLock {
    pub fn take(folder: &Path) -> io::Result<SiblingLock> {
        let path = Self::path_for(folder).ok_or(io::ErrorKind::InvalidInput)?;
        let held = HeldLock::try_hold(File::create_new(&path)?)?;
        if !path.try_exists()? {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        Ok(Self { folder: folder.into(), path, held: Some(held) })
    }
}

use crate::HeldLock;
use std::{fs, io, path::Path};

pub fn hold_copy(folder: &Path) -> io::Result<HeldLock> {
    HeldLock::try_hold(fs::File::create_new(folder.join(".cjin-lock"))?).map_err(io::Error::from)
}

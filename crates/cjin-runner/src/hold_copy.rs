use crate::HeldLock;
use std::{fs, io, path::Path};

pub fn hold_copy(folder: &Path) -> io::Result<HeldLock> {
    let lock = HeldLock::try_hold(fs::File::create_new(folder.join(".cjin-lock"))?)?;
    fs::write(folder.join(".cjin-holder"), format!("cjin {}", std::process::id()))?;
    Ok(lock)
}

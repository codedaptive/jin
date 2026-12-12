use std::fs::File;
use std::io;

pub(crate) fn lock_busy(file: &File) -> io::Result<bool> {
    if super::try_lock(file)? {
        file.unlock()?;
        return Ok(false);
    }
    Ok(true)
}

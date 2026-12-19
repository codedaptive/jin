use std::{fs, io, path::Path};

pub fn hold_copy(folder: &Path) -> io::Result<fs::File> {
    let lock = fs::File::create_new(folder.join(".cjin-lock"))?;
    lock.try_lock()?;
    fs::write(folder.join(".cjin-holder"), format!("cjin {}", std::process::id()))?;
    Ok(lock)
}

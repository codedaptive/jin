use std::fs::File;
use std::io;
use std::path::Path;
use std::time::SystemTime;

pub fn share_copy(path: &Path) -> io::Result<File> {
    let file = File::open(path)?;
    file.lock_shared()?;
    if !path.try_exists()? {
        return Err(io::ErrorKind::NotFound.into());
    }
    file.set_modified(SystemTime::now())?;
    Ok(file)
}

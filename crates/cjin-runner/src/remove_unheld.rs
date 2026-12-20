use crate::HeldLock;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn remove_unheld(dir: &Path) -> bool {
    let Some(name) = dir.file_name() else { return false };
    let Ok(_lock) = lock_work(dir) else { return false };
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let old = dir.with_file_name(format!(".old-{}-{}-{nanos}", name.to_string_lossy(), std::process::id()));
    if fs::rename(dir, &old).is_err() {
        return false;
    }
    let _ = fs::remove_dir_all(old);
    true
}

fn lock_work(dir: &Path) -> io::Result<Option<HeldLock>> {
    match File::options().read(true).write(true).open(dir.join(".cjin-lock")) {
        Ok(file) => Ok(Some(HeldLock::try_hold(file)?)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

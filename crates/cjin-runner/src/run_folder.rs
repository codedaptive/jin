use crate::{HeldLock, remove_folder};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

pub struct RunFolder {
    path: PathBuf,
    _lock: HeldLock,
}

impl RunFolder {
    pub fn make(parent: &Path, prefix: &str) -> std::io::Result<RunFolder> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        fs::create_dir_all(parent)?;
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("{prefix}{}-{n}-{nanos}", std::process::id());
            if Path::new(&name).file_name() != Some(name.as_ref()) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let path = parent.join(&name);
            match fs::create_dir(&path) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                result => result?,
            }
            let lock_path = path.join(".cjin-lock");
            let file = fs::File::create_new(&lock_path).inspect_err(|_| {
                let _ = fs::remove_dir(&path);
            })?;
            match HeldLock::try_hold(file) {
                Ok(lock) if lock_path.try_exists()? => return Ok(Self { path, _lock: lock }),
                Ok(_) | Err(fs::TryLockError::WouldBlock) => continue,
                Err(fs::TryLockError::Error(e)) => {
                    remove_folder(parent, &name);
                    return Err(e);
                }
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        if let (Some(parent), Some(name)) = (self.path.parent(), self.path.file_name().and_then(|n| n.to_str())) {
            remove_folder(parent, name);
        }
    }
}

#[cfg(test)]
#[path = "run_folder_tests.rs"]
mod tests;

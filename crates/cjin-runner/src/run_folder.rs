use crate::HeldLock;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RunFolder {
    path: PathBuf,
    _lock: HeldLock,
}

impl RunFolder {
    pub fn make(parent: &Path, prefix: &str) -> std::io::Result<RunFolder> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        fs::create_dir_all(parent)?;
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        let start = nanos.wrapping_add(u64::from(std::process::id()).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("{prefix}{}", run_name(start.wrapping_add(n)));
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
                    if let Err(error) = procio::remove_folder(parent, &name) {
                        let _ = writeln!(io::stderr(), "could not remove {}: {error}", path.display());
                    }
                    return Err(e);
                }
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn run_name(value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut rest = value % 36_u64.pow(8);
    let mut name = [b'0'; 8];
    for slot in name.iter_mut().rev() {
        *slot = DIGITS[(rest % 36) as usize];
        rest /= 36;
    }
    name.iter().map(|&digit| char::from(digit)).collect()
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        if let (Some(parent), Some(name)) = (self.path.parent(), self.path.file_name().and_then(|n| n.to_str())) {
            if let Err(error) = procio::remove_folder(parent, name) {
                let _ = writeln!(io::stderr(), "could not remove {}: {error}", self.path.display());
            }
        }
    }
}

#[cfg(test)]
#[path = "run_folder_tests.rs"]
mod tests;

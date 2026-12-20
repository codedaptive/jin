use cjin_runner::HeldLock;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

pub(super) fn run_bin(state: &Path) -> io::Result<(PathBuf, HeldLock)> {
    let bin = state.join("bin");
    fs::create_dir_all(&bin)?;
    loop {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let dir = bin.join(format!("run-{}-{nanos}", std::process::id()));
        let path = dir.with_extension("lock");
        let file = match fs::File::create_new(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            result => result?,
        };
        #[cfg(unix)]
        let opened = file.try_clone()?;
        let held = match HeldLock::try_hold(file) {
            Ok(held) => held,
            Err(fs::TryLockError::WouldBlock) => continue,
            Err(fs::TryLockError::Error(e)) => return Err(e),
        };
        #[cfg(unix)]
        if !super::still_locked::still_locked(&path, &opened) {
            continue;
        }
        #[cfg(not(unix))]
        if !path.try_exists()? {
            continue;
        }
        if let Err(e) = fs::create_dir(&dir) {
            let _ = fs::remove_file(path);
            if e.kind() == io::ErrorKind::AlreadyExists { continue; }
            return Err(e);
        }
        return Ok((dir, held));
    }
}

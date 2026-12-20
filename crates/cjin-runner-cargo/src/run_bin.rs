use super::sweep_bin::sweep_bin;
use cjin_runner::HeldLock;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

pub(super) fn run_bin(state: &Path) -> io::Result<(PathBuf, HeldLock)> {
    let bin = state.join("bin");
    fs::create_dir_all(&bin)?;
    sweep_bin(&bin);
    loop {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let dir = bin.join(format!("run-{}-{nanos}", std::process::id()));
        match fs::create_dir(&dir) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            result => result?,
        }
        let path = dir.join(".cjin-lock");
        let file = fs::File::create_new(&path)?;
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
        return Ok((dir, held));
    }
}

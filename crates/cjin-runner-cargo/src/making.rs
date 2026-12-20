use cjin_runner::HeldLock;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub(super) struct Making {
    path: PathBuf,
    _held: HeldLock,
    keep: bool,
}

impl Making {
    pub(super) fn keep(mut self) {
        self.keep = true;
    }

    pub(super) fn hold(target: &Path, create: bool) -> io::Result<Option<Self>> {
        let mut path = target.to_path_buf();
        path.as_mut_os_string().push(".lock");
        loop {
            let file = fs::File::options().read(true).write(true).create(create).truncate(false).open(&path)?;
            #[cfg(unix)]
            let opened = file.try_clone()?;
            let held = match HeldLock::try_hold(file) {
                Ok(held) => held,
                Err(fs::TryLockError::WouldBlock) => return Ok(None),
                Err(fs::TryLockError::Error(e)) => return Err(e),
            };
            #[cfg(unix)]
            let current = super::still_locked::still_locked(&path, &opened);
            #[cfg(not(unix))]
            let current = path.try_exists()?;
            if current {
                return Ok(Some(Self { path, _held: held, keep: false }));
            }
            if !create {
                return Ok(None);
            }
        }
    }
}

impl Drop for Making {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

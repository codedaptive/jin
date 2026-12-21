use super::{placement::placement, sweep_runs::sweep_runs};
use crate::{still_locked::still_locked, unique_id::unique_id};
use cjin_runner::HeldLock;
use std::{fs, path::{Path, PathBuf}};

pub(crate) struct RunFolder {
    pub(crate) path: PathBuf,
    lock: PathBuf,
    _held: HeldLock,
}

impl RunFolder {
    pub(crate) fn open(top: &Path) -> Option<Self> {
        let id = unique_id();
        let (parent, name) = placement(top, &id)?;
        if parent.is_symlink() { return None; }
        sweep_runs(&parent, if name == id { "" } else { "ccjin-" });
        fs::create_dir_all(&parent).ok()?;
        let lock = parent.join(format!("{name}.lock"));
        let file = fs::File::options().read(true).write(true).create_new(true).open(&lock).ok()?;
        let opened = file.try_clone().ok()?;
        let held = HeldLock::try_hold(file).ok()?;
        let path = parent.join(name);
        if fs::create_dir(&path).is_err() {
            let _ = fs::remove_file(lock);
            return None;
        }
        if !still_locked(&lock, &opened) {
            let _ = fs::remove_dir_all(path);
            return None;
        }
        Some(Self { path, lock, _held: held })
    }

    pub(crate) fn close(self) {
        let _ = fs::remove_dir_all(self.path);
        let _ = fs::remove_file(self.lock);
    }
}

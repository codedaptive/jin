use super::{Slot, TestBuilds};
use crate::package_name::package_name;
use crate::{folder_key::folder_key, shown, started_line::started_line, sweep_gone::sweep_gone};
use cjin_runner::{FILLING, HeldLock};
use std::{fs, io, path::{Path, PathBuf}};

impl TestBuilds {
    pub fn hold(&self, root: &str) -> Result<PathBuf, String> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(slot) = slots.get(root) { return Ok(slot.path.clone()); }
        let work = self.state.join("work");
        self.sweep.call_once(|| sweep_gone(&work));
        let key = work.join(folder_key(&self.top));
        let error = |e: io::Error| format!("4:{}: {e}", key.display());
        fs::create_dir_all(&key).map_err(error)?;
        fs::write(key.join(".cjin-folder"), self.top.to_string_lossy().as_bytes()).map_err(error)?;
        let (path, lock) = acquire(&key.join(package_name(root))).map_err(error)?;
        fs::File::options().write(true).open(path.join(".cjin-lock"))
            .and_then(|file| file.set_modified(std::time::SystemTime::now())).map_err(error)?;
        cjin_runner::bound_working(&self.state, &path);
        if path.join(FILLING).try_exists().map_err(error)? {
            cjin_runner::clear_except(&path, &[".cjin-lock"]).map_err(error)?;
        }
        let empty = fs::read_dir(&path).map_err(error)?.all(|e| e.is_ok_and(|f| f.file_name() == ".cjin-lock"));
        let origin = if empty { self.fill(root, &path).map_err(error)? } else { None };
        let started = started_line(shown(root), self.base.as_deref(), origin.as_ref().map(|r| r.commit.as_str()), empty);
        slots.insert(root.into(), Slot { path: path.clone(), _lock: lock, started, origin });
        Ok(path)
    }
}

fn acquire(package: &Path) -> io::Result<(PathBuf, HeldLock)> {
    for n in 0.. {
        let path = package.join(n.to_string());
        fs::create_dir_all(&path)?;
        let file = fs::File::options().create(true).truncate(false).read(true).write(true).open(path.join(".cjin-lock"))?;
        match HeldLock::try_hold(file) {
            Ok(lock) => return Ok((path, lock)),
            Err(fs::TryLockError::WouldBlock) => continue,
            Err(fs::TryLockError::Error(e)) => return Err(e),
        }
    }
    unreachable!()
}

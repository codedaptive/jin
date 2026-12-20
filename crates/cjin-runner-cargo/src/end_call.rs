use super::{discard::discard, origin::Origin, rebase_dep_info::rebase_dep_info, recorded::recorded, Cargo};
use cjin_runner::{caches, evicted};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

impl Cargo<'_> {
    pub(super) fn end_call(&self) {
        let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        outputs.staged.clear();
        if let Some((dir, _held)) = self.run_bin.lock().unwrap_or_else(|e| e.into_inner()).take() {
            discard(&dir, &self.ctx.state.join("bin"), &dir.file_name().unwrap_or_default().to_string_lossy());
            let _ = fs::remove_file(dir.with_extension("lock"));
        }
        let mut slots = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = std::mem::take(&mut *self.pending.lock().unwrap_or_else(|e| e.into_inner()));
        for (workspace, mut target) in slots.drain() {
            let Ok(key) = target.canonicalize() else { continue };
            if !outputs.locks.contains_key(&key) {
                continue;
            }
            let origin = pending.remove(&workspace).filter(|origin| origin.target == target);
            let old_name = target.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let dir = self.cache_dir(&workspace);
            let lock = self.ctx.state.join("cargo-place").join(dir.file_name().unwrap_or_default()).with_extension("lock");
            if !origin.is_some_and(|origin| publish(&dir, &lock, &origin, &mut target).is_ok()) {
                discard(&target, &self.ctx.state.join("cargo-work"), &old_name);
            }
            outputs.locks.remove(&key);
        }
    }
}

impl Drop for Cargo<'_> {
    fn drop(&mut self) {
        self.end_call();
    }
}

fn publish(dir: &Path, lock: &Path, origin: &Origin, current: &mut PathBuf) -> io::Result<()> {
    let dest = dir.join(&origin.commit);
    if recorded(&dest) {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::create_dir_all(dir)?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let suffix = format!("{}-{nanos}", std::process::id());
    let temp = dir.join(format!(".tmp-{suffix}"));
    fs::rename(&origin.target, &temp)?;
    *current = temp;
    if !rebase_dep_info(current, &origin.top, &origin.target, &origin.top, &origin.target)? {
        return Err(io::ErrorKind::InvalidData.into());
    }
    origin.write(current)?;
    fs::remove_file(current.join(".cjin-holder"))?;
    fs::remove_file(current.join(".cjin-folder"))?;
    let old = dir.join(format!(".old-{}-{suffix}", origin.commit));
    place_locked(lock, current, &dest, &old)?;
    let _ = fs::remove_dir_all(&old);
    for name in evicted(&caches(dir), 3) {
        let old = dir.join(format!(".old-{name}-{suffix}"));
        if fs::rename(dir.join(name), &old).is_ok() {
            let _ = fs::remove_dir_all(old);
        }
    }
    Ok(())
}

fn place_locked(lock: &Path, current: &Path, dest: &Path, old: &Path) -> io::Result<()> {
    fs::create_dir_all(lock.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let file = fs::File::options().create(true).truncate(false).write(true).open(lock)?;
    let _held = cjin_runner::HeldLock::try_hold(file).map_err(|_| io::ErrorKind::AlreadyExists)?;
    if recorded(dest) {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    if dest.try_exists()? {
        if cjin_runner::stop_requested() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        fs::rename(dest, old)?;
    }
    fs::rename(current, dest)
}

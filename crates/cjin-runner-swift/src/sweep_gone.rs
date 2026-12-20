use cjin_runner::HeldLock;
use std::{fs, io, path::Path, time::SystemTime};

pub(crate) fn sweep_gone(work: &Path) {
    for key in fs::read_dir(work).into_iter().flatten().flatten() {
        if !key.file_type().is_ok_and(|t| t.is_dir()) { continue; }
        let dir = key.path();
        let gone = fs::read_to_string(dir.join(".cjin-folder")).is_ok_and(|top| {
            !top.is_empty() && matches!(Path::new(&top).try_exists(), Ok(false))
        });
        let _ = sweep_slots(&dir, gone);
    }
}

fn sweep_slots(key: &Path, mut remove_key: bool) -> io::Result<()> {
    let mut locked = Vec::new();
    for package in fs::read_dir(key)? {
        let package = package?;
        if !package.file_type()?.is_dir() { continue; }
        for slot in fs::read_dir(package.path())? {
            let slot = slot?;
            if !slot.file_type()?.is_dir() { continue; }
            let path = slot.path();
            let lock = path.join(".cjin-lock");
            if lock.try_exists()? {
                match lock_current(&lock) {
                    Ok(held) => locked.push((path, held)),
                    Err(_) => remove_key = false,
                }
            } else if slot.file_name().as_encoded_bytes().starts_with(b".old-") {
                let _ = fs::remove_dir_all(path);
            }
        }
    }
    if remove_key { return fs::remove_dir_all(key); }
    for (path, _held) in locked { discard(&path); }
    Ok(())
}

fn lock_current(path: &Path) -> io::Result<HeldLock> {
    let file = fs::File::options().read(true).write(true).open(path)?;
    #[cfg(unix)]
    let opened = file.metadata()?;
    let held = HeldLock::try_hold(file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let current = fs::metadata(path)?;
        if (opened.dev(), opened.ino()) != (current.dev(), current.ino()) {
            return Err(io::ErrorKind::NotFound.into());
        }
    }
    Ok(held)
}

pub(crate) fn discard(path: &Path) {
    let old = path.with_file_name(format!(".old-{}", unique_id()));
    if fs::rename(path, &old).is_ok() {
        let _ = fs::remove_dir_all(old);
    }
}

pub(crate) fn unique_id() -> String {
    let elapsed = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    format!("{}-{}", std::process::id(), elapsed.as_nanos())
}

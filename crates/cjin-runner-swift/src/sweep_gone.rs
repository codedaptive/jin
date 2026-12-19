use std::{fs, io, path::Path};

pub(crate) fn sweep_gone(work: &Path) {
    for key in fs::read_dir(work).into_iter().flatten().flatten() {
        if !key.file_type().is_ok_and(|t| t.is_dir()) { continue; }
        let dir = key.path();
        let Ok(top) = fs::read_to_string(dir.join(".cjin-folder")) else { continue };
        if top.is_empty() || !matches!(Path::new(&top).try_exists(), Ok(false)) { continue; }
        if let Ok(_locks) = lock_slots(&dir) {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

fn lock_slots(key: &Path) -> io::Result<Vec<fs::File>> {
    let mut locks = Vec::new();
    for package in fs::read_dir(key)? {
        let package = package?;
        if !package.file_type()?.is_dir() { continue; }
        for slot in fs::read_dir(package.path())? {
            let slot = slot?;
            if !slot.file_type()?.is_dir() { continue; }
            let path = slot.path().join(".cjin-lock");
            if path.try_exists()? {
                let lock = fs::File::options().read(true).write(true).open(path)?;
                lock.try_lock().map_err(io::Error::from)?;
                locks.push(lock);
            }
        }
    }
    Ok(locks)
}

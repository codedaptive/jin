use crate::still_locked::still_locked;
use cjin_runner::HeldLock;
use std::{fs, path::Path};

pub(crate) fn sweep_runs(parent: &Path, prefix: &str) {
    let Ok(entries) = fs::read_dir(parent) else { return };
    for entry in entries.flatten() {
        let mut name = entry.file_name();
        if !name.as_encoded_bytes().starts_with(prefix.as_bytes()) { continue; }
        let Ok(kind) = entry.file_type() else { continue };
        let lock = name.as_encoded_bytes().ends_with(b".lock");
        if kind.is_dir() && !lock {
            name.push(".lock");
            sweep_run(&entry.path(), &parent.join(name), true);
        } else if kind.is_file() && lock {
            sweep_run(&entry.path().with_extension(""), &entry.path(), false);
        }
    }
}

fn sweep_run(dir: &Path, lock: &Path, create: bool) {
    if !create && !matches!(dir.try_exists(), Ok(false)) { return; }
    let Some(_held) = lock_run(lock, create) else { return };
    if create { let _ = fs::remove_dir_all(dir); }
    let _ = fs::remove_file(lock);
}

fn lock_run(path: &Path, create: bool) -> Option<HeldLock> {
    let file = fs::File::options().read(true).write(true).create(create).truncate(false).open(path).ok()?;
    let opened = file.try_clone().ok()?;
    let held = HeldLock::try_hold(file).ok()?;
    still_locked(path, &opened).then_some(held)
}

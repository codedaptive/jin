use super::discard::discard;
use cjin_runner::HeldLock;
use std::fs;
use std::path::Path;

pub(super) fn sweep_bin(bin: &Path) {
    let Ok(entries) = fs::read_dir(bin) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        let name = entry.file_name();
        let run = name.as_encoded_bytes().starts_with(b"run-");
        if kind.is_dir() && run {
            let mut lock = name.clone();
            lock.push(".lock");
            sweep_run(bin, &path, &bin.join(lock), true);
        } else if kind.is_file() && run && name.as_encoded_bytes().ends_with(b".lock") {
            sweep_run(bin, &path.with_extension(""), &path, false);
        } else if kind.is_file() {
            let _ = fs::remove_file(path);
        } else if kind.is_dir() && name.as_encoded_bytes().starts_with(b".old-") {
            let _ = fs::remove_dir_all(path);
        }
    }
}

fn sweep_run(bin: &Path, dir: &Path, path: &Path, create: bool) {
    let Some(_held) = lock_run(path, create) else { return };
    if dir.is_dir() {
        discard(dir, bin, &dir.file_name().unwrap_or_default().to_string_lossy());
    }
    let _ = fs::remove_file(path);
}

fn lock_run(path: &Path, create: bool) -> Option<HeldLock> {
    let file = fs::File::options().read(true).write(true).create(create).truncate(false).open(path).ok()?;
    #[cfg(unix)]
    let opened = file.try_clone().ok()?;
    let held = HeldLock::try_hold(file).ok()?;
    #[cfg(unix)]
    if !super::still_locked::still_locked(path, &opened) {
        return None;
    }
    Some(held)
}

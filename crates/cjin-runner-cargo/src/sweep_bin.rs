use super::discard::discard;
use cjin_runner::HeldLock;
use std::fs;
use std::path::Path;

pub(super) fn sweep_bin(bin: &Path) {
    let Ok(entries) = fs::read_dir(bin) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let dir = entry.path();
        let name = entry.file_name();
        if kind.is_file() {
            let _ = fs::remove_file(dir);
        } else if kind.is_dir() && name.as_encoded_bytes().starts_with(b".old-") {
            let _ = fs::remove_dir_all(dir);
        } else if kind.is_dir() && name.as_encoded_bytes().starts_with(b"run-") {
            let Some(_held) = lock_run(&dir) else { continue };
            discard(&dir, bin, &name.to_string_lossy());
        }
    }
}

fn lock_run(dir: &Path) -> Option<HeldLock> {
    let path = dir.join(".cjin-lock");
    let file = fs::File::options().read(true).write(true).open(&path).ok()?;
    #[cfg(unix)]
    let opened = file.try_clone().ok()?;
    let held = HeldLock::try_hold(file).ok()?;
    #[cfg(unix)]
    if !super::still_locked::still_locked(&path, &opened) {
        return None;
    }
    Some(held)
}

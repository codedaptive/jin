use std::fs;
use std::path::Path;

pub(super) fn sweep_work(state: &Path) {
    let work = state.join("cargo-work");
    let Ok(entries) = fs::read_dir(&work) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let dir = entry.path();
        let Ok(marker) = fs::read_to_string(dir.join(".cjin-folder")) else { continue };
        let Some(top) = marker.lines().next().filter(|s| !s.is_empty()) else { continue };
        if !matches!(Path::new(top).try_exists(), Ok(false)) {
            continue;
        }
        let Ok(_lock) = lock_work(&dir) else { continue };
        cjin_runner::remove_folder(&work, &entry.file_name().to_string_lossy());
    }
}

fn lock_work(dir: &Path) -> std::io::Result<Option<cjin_runner::HeldLock>> {
    match fs::File::options().read(true).write(true).open(dir.join(".cjin-lock")) {
        Ok(file) => Ok(Some(cjin_runner::HeldLock::try_hold(file)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn sweep_work(state: &Path) {
    let work = state.join("cargo-work");
    let Ok(entries) = fs::read_dir(&work) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let dir = entry.path();
        let name = entry.file_name();
        let Ok(_lock) = lock_work(&dir, name.as_encoded_bytes().starts_with(b".old-")) else { continue };
        discard(&dir, &work, &name.to_string_lossy());
    }
}

pub(super) fn discard(dir: &Path, work: &Path, name: &str) {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let old = work.join(format!(".old-{name}-{}-{nanos}", std::process::id()));
    if fs::rename(dir, &old).is_ok() {
        let _ = fs::remove_dir_all(old);
    }
}

fn lock_work(dir: &Path, old: bool) -> std::io::Result<cjin_runner::HeldLock> {
    let path = dir.join(".cjin-lock");
    let mut options = fs::File::options();
    options.read(true).write(true);
    let file = match options.open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if !old {
                let marker = fs::read_to_string(dir.join(".cjin-folder"))?;
                let Some(top) = marker.lines().next().filter(|s| !s.is_empty()) else { return Err(e) };
                if Path::new(top).try_exists()? {
                    return Err(e);
                }
            }
            options.create_new(true).open(&path)?
        }
        Err(e) => return Err(e),
    };
    #[cfg(unix)]
    let opened = file.metadata()?;
    let held = cjin_runner::HeldLock::try_hold(file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let current = fs::symlink_metadata(path)?;
        if (opened.dev(), opened.ino()) != (current.dev(), current.ino()) {
            return Err(std::io::ErrorKind::NotFound.into());
        }
    }
    Ok(held)
}

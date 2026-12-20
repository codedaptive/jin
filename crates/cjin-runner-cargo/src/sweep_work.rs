use super::discard::discard;
use std::fs;
use std::path::Path;

pub(super) fn sweep_work(state: &Path) {
    let work = state.join("cargo-work");
    let Ok(entries) = fs::read_dir(&work) else { return };
    let mut directories = Vec::new();
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let name = entry.file_name();
        let old = name.as_encoded_bytes().starts_with(b".old-");
        if kind.is_dir() {
            directories.push((entry.path(), name, old));
        } else if kind.is_file() && !old && name.as_encoded_bytes().ends_with(b".lock") {
            sweep_making(&work, &entry.path().with_extension(""));
        }
    }
    for (dir, name, old) in directories {
        let _making;
        if !old {
            let Ok(Some(making)) = super::making::Making::hold(&dir, true) else { continue };
            _making = making;
        }
        let Ok(_lock) = lock_work(&dir, old) else { continue };
        discard(&dir, &work, &name.to_string_lossy());
    }
}

fn sweep_making(work: &Path, dir: &Path) {
    let Some(name) = dir.file_name() else { return };
    let Ok(Some(_making)) = super::making::Making::hold(dir, false) else { return };
    if dir.symlink_metadata().is_ok_and(|meta| meta.is_dir())
        && !dir.join(".cjin-lock").try_exists().unwrap_or(true)
    {
        discard(dir, work, &name.to_string_lossy());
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
    let opened = file.try_clone()?;
    let held = cjin_runner::HeldLock::try_hold(file)?;
    #[cfg(unix)]
    if !super::still_locked::still_locked(&path, &opened) {
        return Err(std::io::ErrorKind::NotFound.into());
    }
    Ok(held)
}

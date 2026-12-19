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
        let Ok(marker) = fs::read_to_string(dir.join(".cjin-folder")) else { continue };
        let Some(top) = marker.lines().next().filter(|s| !s.is_empty()) else { continue };
        if !matches!(Path::new(top).try_exists(), Ok(false)) {
            continue;
        }
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let old = work.join(format!(".old-{}-{}-{nanos}", entry.file_name().to_string_lossy(), std::process::id()));
        if fs::rename(&dir, &old).is_ok() {
            let _ = fs::remove_dir_all(old);
        }
    }
}

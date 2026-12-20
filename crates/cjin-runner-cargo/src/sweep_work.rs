use std::fs;
use std::path::Path;

pub(super) fn sweep_work(state: &Path) {
    let Ok(entries) = fs::read_dir(state.join("cargo-work")) else { return };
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
        cjin_runner::remove_unheld(&dir);
    }
}

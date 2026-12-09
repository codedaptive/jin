use std::path::{Path, PathBuf};

/// The folder of ccjin's logs: `<local_app_data>/ccjin` on Windows when set, else `<home>/.local/state/ccjin`.
pub fn state_dir(home: &Path, local_app_data: Option<&Path>, windows: bool) -> PathBuf {
    match local_app_data.filter(|lad| windows && !lad.as_os_str().is_empty()) {
        Some(lad) => lad.join("ccjin"),
        None => home.join(".local").join("state").join("ccjin"),
    }
}

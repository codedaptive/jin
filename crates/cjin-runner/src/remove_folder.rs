use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, path::Path};

pub fn remove_folder(dir: &Path, name: &str) {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let old = dir.join(format!(".old-{name}-{}-{nanos}", std::process::id()));
    if fs::rename(dir.join(name), &old).is_ok() {
        let _ = fs::remove_dir_all(old);
    }
}

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn discard(dir: &Path, work: &Path, name: &str) {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let old = work.join(format!(".old-{name}-{}-{nanos}", std::process::id()));
    if fs::rename(dir, &old).is_ok() {
        let _ = fs::remove_dir_all(old);
    }
}

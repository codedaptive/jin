use crate::doomed_work::IDLE;
use std::fs::{self, File, Metadata};
use std::io;
use std::path::Path;
use std::time::SystemTime;

pub fn sweep_copies(bin: &Path) {
    let Ok(entries) = fs::read_dir(bin) else { return };
    let now = SystemTime::now();
    let idle = |metadata: io::Result<Metadata>| {
        metadata.and_then(|m| m.modified()).is_ok_and(|used| {
            now.duration_since(used).is_ok_and(|age| age > IDLE)
        })
    };
    for entry in entries.flatten() {
        if entry.file_name().as_encoded_bytes().ends_with(b".partial")
            || !entry.file_type().is_ok_and(|kind| kind.is_file())
            || !idle(entry.metadata())
        {
            continue;
        }
        let Ok(file) = File::open(entry.path()) else { continue };
        if file.try_lock().is_ok() && idle(file.metadata()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

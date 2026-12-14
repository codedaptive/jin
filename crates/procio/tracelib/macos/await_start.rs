//! Do not return a new pid to a caller that can kill it before dyld runs the constructor.
use crate::{config::Config, record_bytes::record_bytes, under_protected_folder::under_protected_folder};
use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant};

/// Each layer publishes the pid only after writing a whole start. Wait for the last layer.
/// A suspended child or an image that drops the library must not block its parent indefinitely.
/// The collector checks again after the run and rejects any launch still missing its start.
pub(super) fn await_start(config: &Config, pid: u32, program: &CStr) {
    if under_protected_folder(Path::new(OsStr::from_bytes(program.to_bytes()))) {
        return;
    }
    let Some(last) = config.reports.last() else { return };
    let pid = pid.to_string();
    let path = last.folder.join(&pid);
    let deadline = Instant::now() + Duration::from_millis(100);
    while !path.is_file() {
        if Instant::now() >= deadline {
            for report in &config.reports {
                if !report.folder.join(&pid).is_file() {
                    report.append(&record_bytes(b'N', &[pid.as_bytes()]));
                }
            }
            break;
        }
        std::thread::sleep(Duration::from_micros(100));
    }
}

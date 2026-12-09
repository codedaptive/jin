//! append_state_log: the one write to a log in the state folder.
//!
//! No sibling ZUT: it writes files on disk; its tests are the zone integration tests in
//! `home/integration/append_state_log_tests.rs`.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Appends `line` and a newline to the log `name` in the state folder `state` (as `state_dir` works it out) in one
/// write, making its folders if missing. The logs are a convenience, so every failure is silent and no state folder
/// writes nothing. A symlink found at the log's path is left alone and not written through; the check is made just
/// before the file is opened, so a symlink put there between the check and the open is not caught (a known gap,
/// accepted for a convenience log).
pub fn append_state_log(state: Option<&Path>, name: &str, line: &str) {
    let Some(dir) = state else { return };
    let path = dir.join(name);
    if fs::create_dir_all(dir).is_err() || fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open(&path) {
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

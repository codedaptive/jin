use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Appends `line` and a newline to `{home}/.local/state/tensile/savings.jsonl` in one write, making its folders if
/// missing. The log is a convenience, so every failure is silent and no home writes nothing. A symlink found at the
/// log's path is left alone and not written through; the check is made just before the file is opened, so a symlink
/// put there between the check and the open is not caught (a known gap, accepted for a convenience log).
pub fn append_savings_log(home: Option<&Path>, line: &str) {
    let Some(home) = home else { return };
    let dir = home.join(".local/state/tensile");
    let path = dir.join("savings.jsonl");
    if fs::create_dir_all(&dir).is_err() || fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open(&path) {
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

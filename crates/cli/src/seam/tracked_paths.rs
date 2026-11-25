//! tracked_paths: git's tracked paths as the text ccjin names them by.
use std::path::PathBuf;

/// `paths` in their order, split in two: the UTF-8 paths, and the lossy text of each path that is not UTF-8 (kept,
/// so a check file under such a name can be reported rather than missed). On unix the lossy text is read from the
/// path's bytes, so it shows those bytes with each invalid sequence as U+FFFD.
pub(crate) fn tracked_paths(paths: Vec<PathBuf>) -> (Vec<String>, Vec<String>) {
    let mut text = Vec::new();
    let mut not_text = Vec::new();
    for path in paths {
        match path.into_os_string().into_string() {
            Ok(path) => text.push(path),
            Err(raw) => not_text.push(lossy(&raw)),
        }
    }
    (text, not_text)
}

#[cfg(unix)]
fn lossy(raw: &std::ffi::OsStr) -> String {
    use std::os::unix::ffi::OsStrExt;
    String::from_utf8_lossy(raw.as_bytes()).into_owned()
}

#[cfg(not(unix))]
fn lossy(raw: &std::ffi::OsStr) -> String {
    raw.to_string_lossy().into_owned()
}

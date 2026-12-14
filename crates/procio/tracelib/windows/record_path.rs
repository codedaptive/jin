//! `record_path`: writes a path the process used. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::GetCurrentDirectoryW;
use crate::lock_report::lock_report;
use crate::wide_call::wide_call;

/// Writes `path`, as named, after a `cwd` line when the current folder differs from the last one written. A path
/// already written under the same folder is not written again. The folder is read before the report's lock is
/// taken: GetCurrentDirectoryW takes the process's PEB lock, which SetCurrentDirectoryW holds while it opens the
/// folder (a hooked call that waits for the report's lock).
pub fn record_path(path: String, kind: &str) {
    if path.is_empty() {
        return;
    }
    // SAFETY: the buffer holds `capacity` units, as GetCurrentDirectoryW is told.
    let cwd = wide_call(|buffer, capacity| unsafe { GetCurrentDirectoryW(capacity, buffer) })
        .map(|cwd| String::from_utf16_lossy(&cwd))
        .unwrap_or_default();
    let Some(mut report) = lock_report() else { return };
    if !report.seen.insert(format!("{kind}\t{cwd}\t{path}")) {
        return;
    }
    if report.cwd != cwd {
        report.write(&format!("cwd\t{cwd}\n"));
        report.cwd = cwd;
    }
    report.write(&format!("{kind}\t{path}\n"));
}

/// Only a successful exclusive create proves ownership. Other write opens
/// matter when the caller also created the containing directory.
pub fn record_open(path: String, success: bool, exclusive: bool, access: u32) {
    // GENERIC_WRITE, FILE_WRITE_DATA and FILE_APPEND_DATA.
    let kind = match (success, exclusive) {
        (true, true) => "create",
        (true, false) if access & 0x4000_0006 != 0 => "write",
        _ => "path",
    };
    record_path(path, kind);
}

use crate::ffi::GetCurrentDirectoryW;
use crate::lock_report::lock_report;
use crate::open_kind::open_kind;
use crate::thread_name::thread_name;
use crate::wide_call::wide_call;

pub fn record_path(path: String, kind: &str) {
    if path.is_empty() {
        return;
    }
    // SAFETY: the buffer holds `capacity` units, as GetCurrentDirectoryW is told.
    let cwd = wide_call(|buffer, capacity| unsafe { GetCurrentDirectoryW(capacity, buffer) })
        .map(|cwd| String::from_utf16_lossy(&cwd))
        .unwrap_or_default();
    let thread = match kind {
        "path" | "list" | "probe" => thread_name(),
        _ => None,
    };
    let Some(mut report) = lock_report() else { return };
    let first = report.seen.insert(format!("{kind}\t{cwd}\t{path}"));
    let thread = thread.filter(|name| report.seen.insert(format!("named\t{cwd}\t{name}\t{path}")));
    if !first && thread.is_none() {
        return;
    }
    if report.cwd != cwd {
        report.write(&format!("cwd\t{cwd}\n"));
        report.cwd = cwd;
    }
    if first {
        report.write(&format!("{kind}\t{path}\n"));
    }
    if let Some(name) = thread {
        report.write(&format!("named\t{name}\t{path}\n"));
    }
}

pub fn record_open(path: String, success: bool, created: bool, exclusive: bool, access: u32, folder: bool) {
    record_path(path, open_kind(success, created, exclusive, access, folder));
}

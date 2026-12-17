//! `trace_env`: the variables that load the tracer library into a process and tell it where to report.
//!
//! std only and no `crate::` paths: the tracer library compiles this same file (`tracelib/macos/lib.rs` includes it
//! by path) to pass itself on to every process it sees started, so procio and the library build one environment.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Each trace folder holds the reports and the library side by side.
pub(crate) const REPORTS: &str = "reports";
/// A nested run offers this library beside its report folder. Only one copy needs to load.
pub(crate) const LIBRARY: &str = "libjintrace.dylib";
/// The runner puts this marker in each report folder. A lost record removes it.
pub(crate) const INTACT: &str = ".jin-intact";

/// `DYLD_INSERT_LIBRARIES` with `library` first and `existing` (the value the process would otherwise get) after it,
/// colon-joined and never dropped, then `JIN_TRACE_DIR` naming `reports`, one or more report folders. An empty or
/// absent `existing` gives the library alone; an `existing` whose first entry already is the library is kept as it
/// is, so a process that passes its environment on unchanged does not load the library twice.
pub(crate) fn trace_env(library: &Path, reports: &Path, existing: Option<&OsStr>) -> Vec<(OsString, OsString)> {
    let library = library.as_os_str();
    let insert = match existing.filter(|value| !value.is_empty()) {
        None => library.to_owned(),
        Some(value) if value.as_encoded_bytes().split(|byte| *byte == b':').next() == Some(library.as_encoded_bytes()) => {
            value.to_owned()
        }
        Some(value) => {
            let mut joined = library.to_owned();
            joined.push(":");
            joined.push(value);
            joined
        }
    };
    vec![("DYLD_INSERT_LIBRARIES".into(), insert), ("JIN_TRACE_DIR".into(), reports.as_os_str().to_owned())]
}

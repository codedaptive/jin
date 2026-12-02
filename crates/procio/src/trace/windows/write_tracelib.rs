//! `write_tracelib`: put the tracer's library and its reports folder in a traced run's trace folder.
//!
//! No sibling unit tests: it writes real files, which a unit test may not. It is proved on Windows through the
//! traced run by `tests/trace_windows.rs`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The tracer's library, compiled for this target by `build.rs` from `tracelib/windows/` and embedded, since ccjin
/// ships as one binary with nothing installed beside it.
const LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/jin_tracer"));

/// Writes the library to `folder\jin_trace.dll` and makes the empty `folder\reports`, where the library writes one
/// report per process (`<pid>.jtr`); returns the library's path. The first failed write or make is the error, and
/// what was made before it is left for the caller, which removes `folder` whole.
pub(crate) fn write_tracelib(folder: &Path) -> io::Result<PathBuf> {
    let library = folder.join("jin_trace.dll");
    fs::write(&library, LIBRARY)?;
    fs::create_dir(folder.join("reports"))?;
    Ok(library)
}

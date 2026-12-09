//! `run_traced`: a clean run with Jin's tracer watching it (spec s8, "A learning run").
//!
//! No sibling unit tests: it starts a real program. On macOS it is proved by the ZIT `tests/trace_macos.rs`; on
//! Linux by the ZIT `tests/trace_linux.rs`, which runs on Linux; on Windows by `tests/trace_windows.rs`, which runs
//! on Windows.

use crate::clean_run::CleanRun;
use crate::traced_run::TracedRun;
use crate::RunSpec;

/// Runs `spec` as [`run_clean`](crate::run_clean) does (the hang watch, the limit and the tree stop all apply) while
/// the tracer records each path every process of the run reads. Where part of the run could not be watched,
/// `unseen` names the program and why: on Linux, ptrace refused, a 32-bit program (`Compat32`) or a call that could
/// not be read (`ReadLost`). On Windows a library of Jin's is loaded into the program before it runs and
/// into each process it starts through a hooked call; a process it could not be loaded into, or one in the run's job
/// with no report, is `Unseen` as `NotInjected`. On a platform whose tracer is not built, and on macOS or Windows
/// when the tracer's folder or library cannot be put in place, the run is not watched: `read` is empty and `unseen`
/// names the run's program with `TracerCannotStart`, never an empty clean answer.
pub fn run_traced(spec: &RunSpec, clean: &CleanRun) -> TracedRun {
    #[cfg(target_os = "macos")]
    return crate::trace::macos::run_traced_macos::run_traced_macos(spec, clean);
    #[cfg(target_os = "linux")]
    return crate::trace::linux::run_traced_linux(spec, clean);
    #[cfg(windows)]
    return crate::trace::windows::run_traced_windows::run_traced_windows(spec, clean);
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    return crate::trace::untraced::untraced(spec, clean);
}

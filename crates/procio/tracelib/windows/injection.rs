//! `Injection`: what loading Jin's tracing library into another process came to (`inject`). Shared: procio's
//! `trace::windows` and the library both compile this file, so it imports nothing. No unit tests: it is a plain
//! enum; `inject`, which makes it, is proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

/// What `inject` did to the process.
#[derive(Debug)]
pub enum Injection {
    /// The library is loaded: the process writes its own report.
    Loaded,
    /// The process runs as another machine (a 32-bit program, or x64 emulated on ARM64): LoadLibraryW's address
    /// here is not its address there, so nothing was touched.
    OtherArchitecture,
    /// A call failed, with its GetLastError code.
    Failed(
        // Kept for a reader that says why; procio and the library only tell `Loaded` from the rest.
        #[allow(dead_code)] u32,
    ),
    /// The remote LoadLibraryW ran and returned no module.
    NotLoaded,
    /// The remote LoadLibraryW had not ended within the wait; it may still load the library later.
    TimedOut,
}

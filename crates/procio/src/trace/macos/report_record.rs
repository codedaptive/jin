//! `ReportRecord`: one record of a tracer report file, and the format the tracer library writes.
//!
//! The library (`tracelib/macos/`) writes one file per process, `<reports>/<pid>` with the pid in decimal. A file
//! is records back to back; each is one kind byte, then a fixed number of fields, each field ending in a NUL byte:
//! - `S`, 2 fields: the parent's pid (decimal) and the process's own executable path. Written when the file is
//!   opened, so a file starts with one; a process that execs into another traced image appends another.
//! - `R` (open), `T` (probe) and `L` (list), 2 fields: base and path. The base is empty when the path is absolute; else the current folder, or the
//!   folder of an `*at` call's descriptor.
//! - `X`, 3 fields: the pid that will run the program, the program as passed, and its base (as for `R`).
//! - `Y`, 4 fields: the pid, the tool copy, the base for either relative path, and the requested program or script.
//! - `F`, no fields: the `execve` just recorded did not happen.
//!
//! A record cut short at the end of a file makes the trace incomplete.

use std::path::PathBuf;

/// One record of a report file (see the module doc for the bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReportRecord {
    /// `S`: the library started in this process.
    Start {
        ppid: u32,
        // Parsed so each record is read whole and checked; no rule of `traced_result` reads it.
        #[allow(dead_code)]
        exe: PathBuf,
    },
    /// `R`: a path read, listed or asked about.
    Read { base: PathBuf, path: PathBuf, kind: crate::ReadKind },
    /// `X`: process `pid` is about to run `program`.
    Exec { pid: u32, program: PathBuf, base: PathBuf },
    /// A substitution seen by a run without tools. The copy's start cannot vouch for the requested path.
    Protected(PathBuf),
    /// `F`: the last `Exec` of this process (an `execve`) failed.
    ExecFailed,
}

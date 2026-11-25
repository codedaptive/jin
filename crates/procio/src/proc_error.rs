//! `ProcError`: the ways `run` can fail to give an answer. A non-zero exit is not one of them.
//! Copied from Temperare's procio v0.3.0.

use std::ffi::OsString;
use std::time::Duration;

/// Why a program gave no `Output`. Every variant names the program as the caller gave it.
#[derive(Debug)]
pub enum ProcError {
    /// The program is not on PATH, or the path given does not exist. Kept apart from `Spawn` because engines read
    /// it as "not available", which is never "clean".
    NotFound { program: OsString },
    /// Any other OS failure: to start the program, to write its stdin, to read its stdout or stderr, or to wait on it.
    Spawn { program: OsString, io: std::io::Error },
    /// The caller's timeout passed; the program was killed and reaped, on unix its process group was sent a kill
    /// whose result is not checked, and on Windows its job (its whole tree) was terminated. `after` is the caller's
    /// timeout.
    TimedOut { program: OsString, after: Duration },
}

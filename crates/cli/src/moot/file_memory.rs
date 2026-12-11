//! file_memory: one `mootx01 query file_memory` call (spec s16, "How it reaches MOOT").
//!
//! Its sibling test proves the no-time-left case, which starts nothing; integration::moot_mode_tests proves the runs
//! with a stand-in `mootx01`.
use procio::{Cmd, ProcError};
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Instant;

/// Runs `program` with `args` through procio, with the caller's whole environment (MOOT finds its estate through it)
/// and PATH `path`, for at most the time left before `deadline`. True only when the run it started timed out. With no
/// time left it starts nothing and is false. Whatever else comes of it (any exit, any output, an error to start) is
/// dropped and says nothing.
pub fn file_memory(program: &Path, path: &OsStr, args: &[String], deadline: Instant) -> bool {
    let Some(left) = deadline.checked_duration_since(Instant::now()).filter(|left| !left.is_zero()) else {
        return false;
    };
    let cmd = Cmd {
        args: args.iter().map(OsString::from).collect(),
        env: vec![("PATH".into(), path.to_owned())],
        timeout: Some(left),
        ..Cmd::new(program)
    };
    matches!(procio::run(&cmd), Err(ProcError::TimedOut { .. }))
}

//! `version_output`: what a program prints when asked its version.
//!
//! It starts a program, so it has no unit tests; the command it runs is `probe_cmd`'s, tested there. tests/run_check
//! proves it.

use std::ffi::{OsStr, OsString};

use procio::Cmd;

use super::probe_cmd::probe_cmd;

/// Runs `probe_cmd`'s command for `program` with `args` through procio, with empty stdin, and gives its stdout when it
/// exits 0. None when it could not start, ran past the limit or exited otherwise.
pub(crate) fn version_output(base: &Cmd, program: &OsStr, args: &[OsString]) -> Option<String> {
    let out = procio::run(&probe_cmd(base, program, args)).ok()?;
    (out.code == Some(0)).then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

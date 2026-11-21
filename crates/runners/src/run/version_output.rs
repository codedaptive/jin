//! `version_output`: what a program's `--version` prints.
//!
//! It starts a program, so it has no unit tests; tests/run_check proves it.

use std::ffi::OsStr;
use std::time::Duration;

use procio::Cmd;

/// A version print takes well under a second; the limit only stops a stuck toolchain proxy. 10 s is the limit cli
/// already uses for its version reads.
const VERSION_LIMIT: Duration = Duration::from_secs(10);

/// Runs `<program> --version` through procio with `base`'s folder and added environment, empty stdin and the
/// limit above, and gives its stdout when it exits 0. None when it could not start, ran past the limit or exited
/// otherwise.
pub(crate) fn version_output(base: &Cmd, program: &OsStr) -> Option<String> {
    let cmd = Cmd {
        args: vec!["--version".into()],
        cwd: base.cwd.clone(),
        env: base.env.clone(),
        timeout: Some(VERSION_LIMIT),
        ..Cmd::new(program)
    };
    let out = procio::run(&cmd).ok()?;
    (out.code == Some(0)).then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

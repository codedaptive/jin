//! `version_output`: what a program prints when asked its version.
//!
//! It starts a program, so it has no unit tests; tests/run_check proves it.

use std::ffi::{OsStr, OsString};
use std::time::Duration;

use procio::Cmd;

/// A version print takes well under a second; the limit stops a stuck toolchain proxy or any declared tool that
/// does not answer. 10 s leaves a slow first start room and still ends a stuck one soon.
const VERSION_LIMIT: Duration = Duration::from_secs(10);

/// Runs `program` with `args` through procio with `base`'s folder and added environment plus
/// `COREPACK_ENABLE_NETWORK=0`, empty stdin and the limit above, and gives its stdout when it exits 0. None when it
/// could not start, ran past the limit or exited otherwise.
pub(crate) fn version_output(base: &Cmd, program: &OsStr, args: &[OsString]) -> Option<String> {
    // A version probe stops corepack reaching the network: a corepack-managed yarn or pnpm asked its version would
    // otherwise fetch the version a repository pins. Corepack honours COREPACK_ENABLE_NETWORK=0; set after `base`'s,
    // it wins.
    let mut env = base.env.clone();
    env.push(("COREPACK_ENABLE_NETWORK".into(), "0".into()));
    let cmd = Cmd {
        args: args.to_vec(),
        cwd: base.cwd.clone(),
        env,
        timeout: Some(VERSION_LIMIT),
        ..Cmd::new(program)
    };
    let out = procio::run(&cmd).ok()?;
    (out.code == Some(0)).then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

//! `probe_cmd`: the command that asks a program its version for a run.

use std::ffi::{OsStr, OsString};

use procio::Cmd;

use super::version_limit::VERSION_LIMIT;

/// `program` with `args`, in `base`'s folder, with `base`'s added environment then `COREPACK_ENABLE_NETWORK=0`, and
/// `VERSION_LIMIT` as its time limit.
pub(crate) fn probe_cmd(base: &Cmd, program: &OsStr, args: &[OsString]) -> Cmd {
    // A version probe stops corepack reaching the network: a corepack-managed yarn or pnpm asked its version would
    // otherwise fetch the version a repository pins. Corepack honours COREPACK_ENABLE_NETWORK=0; set after `base`'s,
    // it wins.
    let mut env = base.env.clone();
    env.push(("COREPACK_ENABLE_NETWORK".into(), "0".into()));
    Cmd { args: args.to_vec(), cwd: base.cwd.clone(), env, timeout: Some(VERSION_LIMIT), ..Cmd::new(program) }
}

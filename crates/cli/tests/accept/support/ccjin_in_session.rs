use std::path::Path;

use super::ccjin::CCJIN_LIMIT;
use super::ccjin_command::ccjin_command;
use super::{wait_ran, Ran, World};

/// Runs the built ccjin as `ccjin` does, with CODETEAM_SESSION set to `session`, and waits for it (killed past
/// CCJIN_LIMIT, code None). `cmd_env` lets no CODETEAM_* through from the caller, so a case that needs a session
/// names it here.
pub fn ccjin_in_session(w: &World, dir: &Path, args: &[&str], session: &str) -> Ran {
    let mut cmd = ccjin_command(w, dir, args);
    cmd.env("CODETEAM_SESSION", session);
    let child = cmd.spawn().unwrap_or_else(|e| panic!("start ccjin {} in session {session}: {e}", args.join(" ")));
    wait_ran(child, CCJIN_LIMIT)
}

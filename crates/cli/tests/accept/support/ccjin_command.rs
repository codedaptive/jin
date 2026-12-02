use std::path::Path;
use std::process::{Command, Stdio};

use super::{cmd_env, World};

/// The built ccjin with `args` in `dir`, with the world's environment, no stdin and both streams piped, not yet
/// started: what `spawn_ccjin` and `ccjin_in_session` both start.
pub(super) fn ccjin_command(w: &World, dir: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccjin"));
    cmd.args(args).current_dir(dir);
    cmd_env(w, &mut cmd);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd
}

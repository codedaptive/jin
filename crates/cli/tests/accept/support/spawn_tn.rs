use std::path::Path;
use std::process::{Child, Command, Stdio};

use super::{cmd_env, World};

/// Starts the built tn with `args` in `dir`, with the world's environment, no stdin and both streams piped. For a case
/// that must act while tn runs; the caller waits for it with `wait_ran`.
pub fn spawn_tn(w: &World, dir: &Path, args: &[&str]) -> Child {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tn"));
    cmd.args(args).current_dir(dir);
    cmd_env(w, &mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("start tn {}: {e}", args.join(" ")))
}

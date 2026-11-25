use std::path::Path;
use std::process::Command;

use super::{cmd_env, World};

/// Runs git with `args` in `dir`, with the world's environment, and returns its stdout. A git that fails is a fault
/// in the case's set-up, not a finding about ccjin, so it panics with git's stderr (run_case reports it as harness).
pub fn git(w: &World, dir: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(dir);
    cmd_env(w, &mut cmd);
    let out = cmd.output().unwrap_or_else(|e| panic!("start git {}: {e}", args.join(" ")));
    if !out.status.success() {
        panic!("git {} exited {:?}: {}", args.join(" "), out.status.code(), String::from_utf8_lossy(&out.stderr));
    }
    String::from_utf8_lossy(&out.stdout).into_owned()
}

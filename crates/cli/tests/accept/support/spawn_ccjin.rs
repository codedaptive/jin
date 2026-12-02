use std::path::Path;
use std::process::Child;

use super::ccjin_command::ccjin_command;
use super::World;

/// Starts the built ccjin with `args` in `dir`, with the world's environment, no stdin and both streams piped. For a
/// case that must act while ccjin runs; the caller waits for it with `wait_ran`.
pub fn spawn_ccjin(w: &World, dir: &Path, args: &[&str]) -> Child {
    ccjin_command(w, dir, args).spawn().unwrap_or_else(|e| panic!("start ccjin {}: {e}", args.join(" ")))
}

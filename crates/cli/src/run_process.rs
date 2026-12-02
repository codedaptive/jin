//! run_process: one run of the program `ccjin`, from the process to its exit code.
//!
//! No sibling ZUT: it reads the process environment (arguments, working folder, HOME, CODETEAM_SESSION, clock,
//! stdout, stderr); run_main, which it calls with them, has its own tests.
use crate::run_main;
use crate::seam::Wired;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The process's arguments answered by `run_main` against the real seam, for the working folder, HOME and the
/// session; the exit code to end the process with.
pub fn run_process() -> u8 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // When the working folder cannot be read, the program still answers, for ".".
    let folder = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // An empty HOME names no folder; treated as no HOME, so nothing is read or logged relative to here.
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    // An empty or non-UTF-8 CODETEAM_SESSION names no session, so nothing is counted toward the saving.
    let session = std::env::var("CODETEAM_SESSION").ok().filter(|s| !s.is_empty());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_main(&args, &Wired, &folder, home.as_deref(), session.as_deref(), now, &mut stdout, &mut stderr)
}

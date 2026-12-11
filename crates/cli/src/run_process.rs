//! run_process: one run of the program `ccjin`, from the process to its exit code.
//!
//! No sibling ZUT: it reads the process environment (arguments, working folder, HOME or USERPROFILE, LOCALAPPDATA
//! on Windows, CODETEAM_SESSION, CCJIN_TOKENS_SAVED, CCJIN_MOOT, PATH and every value for the scrub, clock, stdout,
//! stderr); run_main_env, which it calls with them, has its own tests.
use crate::moot::MootEnv;
use crate::run_main_env;
use crate::seam::Wired;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The process's arguments answered by `run_main_env` against the real seam, for the working folder, HOME, the state
/// folder's base, the session, the tokens-saved switch and the environment MOOT-aware mode reads; the exit code to
/// end the process with.
pub fn run_process() -> u8 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // When the working folder cannot be read, the program still answers, for ".".
    let folder = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // An empty HOME names no folder; treated as no HOME, so nothing is read or logged relative to here. Windows
    // seldom sets HOME; there the user's folder is USERPROFILE, read only when HOME is unset or empty.
    let home = std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|h| cfg!(windows) && !h.is_empty()))
        .map(PathBuf::from);
    // On Windows the logs live under LOCALAPPDATA when it is set and not empty; elsewhere it is not read.
    let local_app_data =
        cfg!(windows).then(|| std::env::var_os("LOCALAPPDATA")).flatten().filter(|l| !l.is_empty()).map(PathBuf::from);
    // An empty or non-UTF-8 CODETEAM_SESSION names no session; the saving is then credited to the working folder.
    let session = std::env::var("CODETEAM_SESSION").ok().filter(|s| !s.is_empty());
    // A non-UTF-8 CCJIN_TOKENS_SAVED counts as unset, as any value other than 1 or 0 does.
    let tokens_saved = std::env::var_os("CCJIN_TOKENS_SAVED").and_then(|v| v.into_string().ok());
    // A CCJIN_MOOT that is not UTF-8 counts as unset, as any value other than 1 or 0 does.
    let moot = MootEnv {
        moot_var: std::env::var_os("CCJIN_MOOT").and_then(|v| v.into_string().ok()),
        path: std::env::var_os("PATH"),
        env_values: std::env::vars_os().filter_map(|(_, value)| value.into_string().ok()).collect(),
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_main_env(
        &args,
        &Wired,
        &folder,
        home.as_deref(),
        local_app_data.as_deref(),
        session.as_deref(),
        tokens_saved.as_deref(),
        now,
        &moot,
        &mut stdout,
        &mut stderr,
    )
}

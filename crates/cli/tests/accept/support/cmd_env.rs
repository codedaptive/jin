use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::World;

/// The variables a Windows child needs that env_clear removes (see `cmd_env`).
#[cfg(windows)]
const WINDOWS_VARS: [&str; 7] = ["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "PATHEXT", "TEMP", "TMP"];

/// Gives `cmd` the environment every program a case runs gets: PATH is the world's bin (the cargo shim), then the real
/// cargo's folder, then the test process's PATH; HOME is the world's empty home and CARGO_HOME the world's empty cargo
/// home, so cargo writes nothing under the real home; RUSTUP_HOME is the test process's, or the real home's .rustup
/// (the toolchain is only read); RUSTUP_TOOLCHAIN and TMPDIR pass through when set; cargo stays offline, git reads no
/// system config, and CCJIN_ACCEPT_MARK and CCJIN_ACCEPT_PIDS name the world's files. env_clear comes first, so no
/// CODETEAM_*, CARGO_TARGET_DIR or any caller variable other than those set here reaches ccjin from the caller; a
/// case that needs a session sets CODETEAM_SESSION itself, through `ccjin_in_session`.
///
/// On Windows WINDOWS_VARS pass through too when set: what Windows needs to start a program (SYSTEMROOT for the system
/// DLLs, SYSTEMDRIVE, WINDIR), what cmd and PowerShell need to find one (COMSPEC; PATHEXT, by which PowerShell finds
/// the shim's `cargo.cmd`), and the temp folder (TEMP, TMP), Windows' form of TMPDIR.
pub fn cmd_env(w: &World, cmd: &mut Command) {
    let mut path: Vec<PathBuf> = vec![w.bin.clone()];
    path.extend(Path::new(env!("CARGO")).parent().map(Path::to_path_buf));
    if let Some(parent) = env::var_os("PATH") {
        path.extend(env::split_paths(&parent));
    }
    let path = env::join_paths(path).unwrap_or_else(|e| panic!("PATH for a child: {e}"));
    let rustup_home = env::var_os("RUSTUP_HOME").unwrap_or_else(|| w.real_home.join(".rustup").into_os_string());
    cmd.env_clear()
        .env("PATH", path)
        .env("HOME", &w.home)
        .env("CARGO_HOME", &w.cargo_home)
        .env("RUSTUP_HOME", rustup_home)
        .env("CARGO_NET_OFFLINE", "true")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("CCJIN_ACCEPT_MARK", &w.marks)
        .env("CCJIN_ACCEPT_PIDS", &w.pids);
    let pass = ["RUSTUP_TOOLCHAIN", "TMPDIR"].into_iter();
    #[cfg(windows)]
    let pass = pass.chain(WINDOWS_VARS);
    for var in pass {
        if let Some(value) = env::var_os(var) {
            cmd.env(var, value);
        }
    }
}

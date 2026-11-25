use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{install_cargo_shim, World};

/// The shim's file in `bin`, and a stand-in for the real cargo that prints its arguments: /bin/echo on unix; on
/// Windows, which has no echo program, a batch file `echo.cmd` made in `bin`.
#[cfg(not(windows))]
fn shim_and_echo(bin: &Path) -> (PathBuf, PathBuf) {
    (bin.join("cargo"), PathBuf::from("/bin/echo"))
}

#[cfg(windows)]
fn shim_and_echo(bin: &Path) -> (PathBuf, PathBuf) {
    let echo = bin.join("echo.cmd");
    fs::write(&echo, "@echo %*\r\n").unwrap();
    (bin.join("cargo.cmd"), echo)
}

/// The line end the shim's mark line and the stand-in's output end in.
const NL: &str = if cfg!(windows) { "\r\n" } else { "\n" };

fn shim_call(w: &World, shim: &Path, args: &[&str]) -> String {
    let out = Command::new(shim).args(args).env("CCJIN_ACCEPT_MARK", &w.marks).output().unwrap();
    assert!(out.status.success(), "shim exit {:?}", out.status);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
#[ignore = "acceptance: make accept"]
fn the_shim_logs_test_calls_only_and_runs_the_real_cargo() {
    let w = World::new();
    let bin = w.root.join("shimbin");
    fs::create_dir_all(&bin).unwrap();
    let (shim, echo) = shim_and_echo(&bin);
    install_cargo_shim(&bin, &echo);

    assert_eq!(shim_call(&w, &shim, &["test", "x"]), format!("test x{NL}"));
    assert_eq!(fs::read_to_string(&w.marks).unwrap(), format!("cargo test x{NL}"));

    shim_call(&w, &shim, &["--version"]);
    assert_eq!(fs::read_to_string(&w.marks).unwrap(), format!("cargo test x{NL}"));
}

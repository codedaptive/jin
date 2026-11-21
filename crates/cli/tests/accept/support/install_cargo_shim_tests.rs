use std::fs;
use std::path::Path;
use std::process::Command;

use super::{install_cargo_shim, World};

fn shim_call(w: &World, args: &[&str]) -> String {
    let out = Command::new(w.root.join("shimbin/cargo"))
        .args(args)
        .env("TN_ACCEPT_MARK", &w.marks)
        .output()
        .unwrap();
    assert!(out.status.success(), "shim exit {:?}", out.status);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
#[ignore = "acceptance: make accept"]
fn the_shim_logs_test_calls_only_and_runs_the_real_cargo() {
    let w = World::new();
    let bin = w.root.join("shimbin");
    fs::create_dir_all(&bin).unwrap();
    install_cargo_shim(&bin, Path::new("/bin/echo"));

    assert_eq!(shim_call(&w, &["test", "x"]), "test x\n");
    assert_eq!(fs::read_to_string(&w.marks).unwrap(), "cargo test x\n");

    shim_call(&w, &["--version"]);
    assert_eq!(fs::read_to_string(&w.marks).unwrap(), "cargo test x\n");
}

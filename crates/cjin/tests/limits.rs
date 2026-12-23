// codechi:test rit
#![cfg(unix)]
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/ready_ting.rs"]
mod ready_ting;

use ready_ting::ready_ting;
use scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn package_listing_uses_the_configured_build_limit() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    ready_ting(&ting);
    fs::create_dir(top.join("crates")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n").unwrap();
    fs::write(top.join("jin.toml"), r#"levels = ["zut", "zit", "rit"]
[[runner]]
name = "rs"
kind = "cargo"
roots = ["crates"]
[limits]
build = "1s"
"#).unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args).status().unwrap().success(), "git {args:?}");
    }
    let cargo = top.join("cargo");
    fs::write(&cargo, "#!/bin/sh\nsleep 20\nexit 1\n").unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    for args in [&["prove", "--level", "zut", "--plan"][..], &["init"]] {
        let out = ting.cjin().current_dir(top).env("CARGO", &cargo).args(args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(4), "{args:?}: {stderr}");
        assert!(stderr.lines().last().is_some_and(|line| line.contains("tool fault: listing-timeout;")), "{args:?}: {stderr}");
        assert!(stderr.contains("was stopped at the 1 s deadline"), "{args:?}: {stderr}");
    }
}

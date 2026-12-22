// codechi:test validation
#![cfg(unix)]
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/write.rs"]
mod write;

use scratch_ting::ScratchTing;
use write::write;
use std::process::Command;

#[cfg(unix)]
#[test]
fn the_bound_holds_through_a_ting_call_that_never_ends() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert True\n");
    let slow = tools.path().join("ccting");
    std::fs::write(&slow, "#!/bin/sh\nexec sleep 200\n").unwrap();
    std::fs::set_permissions(&slow, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let out = ting.cjin().current_dir(top)
        .env("CJIN_CCTING", &slow).args(["prove", "--level", "zut", "--json", "--within", "1s"]).output().unwrap();
    let took = started.elapsed();
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert!(took < std::time::Duration::from_secs(20), "prove --within 1s waited {took:?} for Ting: {value}");
    assert_eq!(value["exit"], 4, "{value}");
    assert!(value.to_string().contains("was stopped at the bound --within gave this invocation"), "{value}");
    assert!(value.to_string().contains("0 test runs started"), "{value}");
}

#[cfg(unix)]
#[test]
fn the_bound_holds_while_the_roots_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates\"]\n");
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let cargo = tools.path().join("cargo");
    std::fs::write(&cargo, "#!/bin/sh\nexec sleep 60\n").unwrap();
    std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let out = ting.cjin().current_dir(top)
        .env("CARGO", &cargo).args(["prove", "--level", "zut", "--json", "--within", "2s"]).output().unwrap();
    let took = started.elapsed();
    assert!(took < std::time::Duration::from_secs(20), "prove --within 2s waited {took:?} for the roots' discovery: {out:?}");
    assert_ne!(out.status.code(), Some(0), "{out:?}");
}

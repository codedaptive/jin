#![cfg(unix)]

#[allow(dead_code)]
#[path = "../run_check/support.rs"]
mod support;

use checks::Kind;
use runners::{reproduce::reproduce_measure_and_versions, Watch};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;
use support::{check, TempDir};

#[test]
fn reproduction_does_not_inherit_tensiles_rustc() {
    let dir = TempDir::new();
    fs::write(dir.path("tensile.toml"), "[[check]]\nid = 'example'\nkind = 'command'\nrun = ['sh', 'check.sh']\n").unwrap();
    fs::write(dir.path("check.sh"), "exit 0\n").unwrap();
    for args in [
        &["add", "-A"][..],
        &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "-m", "fixture"][..],
    ] {
        let output = Command::new("git").args(args).current_dir(dir.path("")).output().unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    let output = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(dir.path("")).output().unwrap();
    assert!(output.status.success());
    let revision = String::from_utf8(output.stdout).unwrap();

    // The cargo shim lets the run's missing-tool gate find the cargo runner's `cargo` on any machine; it is never run.
    for (name, body) in [
        ("cargo", "#!/bin/sh\nexit 0\n"),
        ("rustc", "#!/bin/sh\nprintf 'rustc 1.70.0 (safe-shim)\\n'\n"),
        ("tensile-rustc", "#!/bin/sh\nprintf 'rustc 1.99.0 (tensile-shim)\\n'\n"),
    ] {
        fs::write(dir.outside(name), body).unwrap();
        fs::set_permissions(dir.outside(name), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = std::env::join_paths(
        std::iter::once(dir.outside("")).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    ).unwrap();
    // Tensile's own environment is set here because this binary holds this one test: no other test reads it.
    std::env::set_var("PATH", path);
    std::env::set_var("RUSTC", dir.outside("tensile-rustc"));
    let check = check(Kind::Test, Some("cargo"), &["sh", "check.sh"]);
    let watch = Watch {
        tick: Duration::from_millis(100),
        alive_every: None,
        ..Watch::default()
    };
    let (result, versions) = reproduce_measure_and_versions(
        &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
    );
    assert!(result.run.report.is_some(), "the check must start: {}", result.run.outcome.reason);
    assert_ne!(versions.get("rustc").map(String::as_str), Some("1.99.0"), "Tensile's own RUSTC reached the probe");
    assert_eq!(versions.get("rustc").map(String::as_str), Some("1.70.0"));
}

#![cfg(unix)] // The cargo shim uses POSIX shell syntax.

#[allow(dead_code)]
#[path = "../run_check/support.rs"]
mod support;

use checks::Kind;
use runners::{reproduce::reproduce_measure_and_versions, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;
use support::{check, script, TempDir};

#[test]
fn reproduce_finds_rustup_homes_in_the_real_home() {
    let dir = TempDir::new();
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

    let home = dir.outside("home");
    let rustup = home.join(".rustup");
    let cargo = home.join(".cargo");
    let set_rustup = dir.outside("other-rustup");
    let set_cargo = dir.outside("other-cargo");
    let shims = dir.outside("shims");
    for folder in [&rustup, &cargo, &set_rustup, &set_cargo, &shims] {
        fs::create_dir_all(folder).unwrap();
    }
    script(&shims.join("rustc"), "printf 'rustc 1.75.0 (shim)\\n'\n", "");
    let path = std::env::join_paths(
        std::iter::once(shims.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    ).unwrap();
    // This binary contains only this test because it changes the process environment.
    std::env::set_var("HOME", &home);
    std::env::set_var("PATH", path);
    std::env::remove_var("RUSTUP_HOME");
    std::env::remove_var("CARGO_HOME");
    let check = check(Kind::Test, Some("cargo"), &["sh", "check.sh"]);
    let watch = Watch { tick: Duration::from_millis(100), alive_every: None, ..Watch::default() };
    for (label, expected_rustup, expected_cargo) in [
        ("unset", &rustup, &cargo),
        ("set", &set_rustup, &set_cargo),
    ] {
        if label == "set" {
            std::env::set_var("RUSTUP_HOME", &set_rustup);
            std::env::set_var("CARGO_HOME", &set_cargo);
        }
        let rustup_word = expected_rustup.to_str().unwrap().replace('\'', "'\\''");
        let cargo_word = expected_cargo.to_str().unwrap().replace('\'', "'\\''");
        script(
            &shims.join("cargo"),
            &format!(
                "[ \"$RUSTUP_HOME\" = '{rustup_word}' ] && [ \"$CARGO_HOME\" = '{cargo_word}' ] || exit 1\n\
                 printf 'cargo 1.75.0 (shim)\\n'\n"
            ),
            "",
        );
        let (result, versions) = reproduce_measure_and_versions(
            &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
        );
        assert!(result.run.report.is_some(), "{label}: the check must start: {}", result.run.outcome.reason);
        assert_eq!(versions.get("cargo").map(String::as_str), Some("1.75.0"), "{label}");
    }
}

#![cfg(unix)] // The cargo shim uses POSIX shell syntax.

#[allow(dead_code)]
#[path = "../run_check/support.rs"]
mod support;

use checks::Kind;
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;
use support::{check, script, TempDir};

#[test]
fn reproduce_finds_rustup_without_exposing_cargo_credentials() {
    let original_home = std::env::var_os("HOME");
    let original_path = std::env::var_os("PATH").unwrap();
    let original_rustup = std::env::var_os("RUSTUP_HOME");
    let dir = TempDir::new();
    fs::write(dir.path("check.sh"), "cargo --version\n").unwrap();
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
    let credentials = home.join(".cargo");
    let cargo_home = dir.outside("jin-cargo-home");
    let set_rustup = dir.outside("other-rustup");
    let set_cargo = dir.outside("other-cargo");
    let shims = dir.outside("shims");
    for folder in [&rustup, &credentials, &cargo_home, &set_rustup, &set_cargo, &shims] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(credentials.join("credentials.toml"), "token = 'private-token'\n").unwrap();
    script(&shims.join("rustc"), "printf 'rustc 1.75.0 (shim)\\n'\n", "");
    let path = std::env::join_paths(
        std::iter::once(shims.clone()).chain(std::env::split_paths(&original_path)),
    ).unwrap();
    // This binary contains only this test because it changes the process environment.
    std::env::set_var("HOME", &home);
    std::env::set_var("PATH", path);
    let mut check = check(Kind::Command, None, &["sh", "check.sh"]);
    check.tools.push("cargo".into());
    let watch = Watch { tick: Duration::from_millis(100), alive_every: None, ..Watch::default() };
    for (label, inherited, expected_rustup, expected_cargo) in [
        ("unset", false, &rustup, &cargo_home),
        ("set", true, &set_rustup, &set_cargo),
    ] {
        std::env::remove_var("RUSTUP_HOME");
        std::env::remove_var("CARGO_HOME");
        if inherited {
            std::env::set_var("RUSTUP_HOME", &set_rustup);
            std::env::set_var("CARGO_HOME", &set_cargo);
        }
        let rustup_word = expected_rustup.to_str().unwrap().replace('\'', "'\\''");
        let cargo_word = expected_cargo.to_str().unwrap().replace('\'', "'\\''");
        script(
            &shims.join("cargo"),
            &format!(
                "[ \"$RUSTUP_HOME\" = '{rustup_word}' ] && [ \"$CARGO_HOME\" = '{cargo_word}' ] && \
                 [ ! -r \"${{CARGO_HOME:-$HOME/.cargo}}/credentials.toml\" ] || exit 1\n\
                 printf 'cargo 1.75.0 (shim)\\n'\n"
            ),
            "",
        );
        let (result, versions) = reproduce_measure_and_versions_in(
            &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
            &cargo_home,
        );
        assert!(result.run.report.is_some(), "{label}: the check must start: {}", result.run.outcome.reason);
        assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{label}: {}", result.run.outcome.reason);
        assert_eq!(versions.get("cargo").map(String::as_str), Some("1.75.0"), "{label}");
    }

    std::env::set_var("PATH", original_path);
    match original_rustup.or_else(|| original_home.map(|home| std::path::PathBuf::from(home).join(".rustup"))
        .filter(|path| path.is_dir()).map(|path| path.into_os_string())) {
        Some(path) => std::env::set_var("RUSTUP_HOME", path),
        None => std::env::remove_var("RUSTUP_HOME"),
    }
    std::env::remove_var("CARGO_HOME");
    // The real cargo on PATH (a rustup proxy where rustup is installed), given the cargo home.
    let (result, versions) = reproduce_measure_and_versions_in(
        &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
        &cargo_home,
    );
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "real proxy: {}", result.run.outcome.reason);
    let version = versions.get("cargo").cloned().unwrap_or_default();
    assert!(version.starts_with(|c: char| c.is_ascii_digit()), "real proxy: cargo version {version:?}");
}

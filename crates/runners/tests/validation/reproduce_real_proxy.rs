// In validation, not a zone test: it starts the machine's real cargo (a rustup proxy where rustup is installed, which
// may reach the network), with the PATH, RUSTUP_HOME and CARGO_HOME this binary was given (else its HOME's .rustup
// and the test's own cargo home) and a scratch HOME. It changes no process environment, since the heap tests beside
// it run in parallel.
use super::support::{check, shell, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;

#[test]
fn reproduce_runs_the_real_cargo_proxy() {
    let dir = TempDir::new();
    fs::write(dir.path("fixture.txt"), "fixture\n").unwrap();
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

    let cargo_home = dir.outside("jin-cargo-home");
    fs::create_dir_all(&cargo_home).unwrap();
    let mut check = check(Kind::Command, None, &shell("cargo --version", "cargo --version"));
    check.tools.push("cargo".into());
    let watch = Watch { tick: Duration::from_millis(100), alive_every: None, ..Watch::default() };
    let (result, versions) = reproduce_measure_and_versions_in(
        &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
        &cargo_home,
    );
    assert_eq!(result.run.outcome.verdict, Verdict::Proven, "real proxy: {}", result.run.outcome.reason);
    let version = versions.get("cargo").cloned().unwrap_or_default();
    assert!(version.starts_with(|c: char| c.is_ascii_digit()), "real proxy: cargo version {version:?}");
}

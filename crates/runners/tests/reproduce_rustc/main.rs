#[allow(dead_code)]
#[path = "../run_check/support.rs"]
mod support;

use checks::Kind;
use runners::{reproduce::reproduce_measure_and_versions_in, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;
use support::{check, script, TempDir};

#[test]
fn reproduction_does_not_inherit_jins_rustc() {
    let dir = TempDir::new();
    let (run, file): (&[&str], &str) =
        if cfg!(windows) { (&["cmd", "/C", "check.cmd"], "check.cmd") } else { (&["sh", "check.sh"], "check.sh") };
    let words = run.iter().map(|word| format!("'{word}'")).collect::<Vec<_>>().join(", ");
    fs::write(dir.path("jin.toml"), format!("[[check]]\nid = 'example'\nkind = 'command'\nrun = [{words}]\n")).unwrap();
    fs::write(dir.path(file), "exit 0\n").unwrap();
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

    // The cargo shim passes the missing-tool gate; `cargo --version` prints nothing, so cargo is unreadable.
    script(&dir.outside("cargo"), "exit 0\n", "exit 0\r\n");
    script(&dir.outside("rustc"), "printf 'rustc 1.70.0 (safe-shim)\\n'\n", "echo rustc 1.70.0 (safe-shim)\r\n");
    let jin_rustc =
        script(&dir.outside("jin-rustc"), "printf 'rustc 1.99.0 (jin-shim)\\n'\n", "echo rustc 1.99.0 (jin-shim)\r\n");
    let path = std::env::join_paths(
        std::iter::once(dir.outside("")).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    ).unwrap();
    // Jin's own environment is set here because this binary holds this one test: no other test reads it.
    std::env::set_var("PATH", path);
    std::env::set_var("RUSTC", jin_rustc);
    let check = check(Kind::Test, Some("cargo"), run);
    let watch = Watch {
        tick: Duration::from_millis(100),
        alive_every: None,
        ..Watch::default()
    };
    let (result, versions) = reproduce_measure_and_versions_in(
        &check, &[], &dir.path(""), revision.trim(), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
        &dir.outside("cargo-home"),
    );
    assert!(result.run.report.is_some(), "the check must start: {}", result.run.outcome.reason);
    assert_ne!(versions.get("rustc").map(String::as_str), Some("1.99.0"), "Jin's own RUSTC reached the probe");
    assert_eq!(versions.get("rustc").map(String::as_str), Some("1.70.0"));
}

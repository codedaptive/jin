use super::{env, fixture, fs, Cargo, Execution, Runner};
use cjin_runner::ListingError;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const DRIVER: &str = r#"#!/bin/sh
echo "$PWD $*" >> "$0.log"
[ "$1" = -V ] || exit 1
case "$PWD" in
    */bad) echo "error: toolchain 'nightly-2099-01-01' is not installed" >&2; exit 1 ;;
    */unknown) echo garbage ;;
    *) echo 'cargo 9.9.9 (stand-in)' ;;
esac
"#;

#[test]
fn cargo_presence_before_build() {
    if env::var_os("JIN_CARGO_PRESENCE").is_none() {
        let home = tempfile::tempdir().unwrap();
        let driver = home.path().join("cargo");
        fs::write(&driver, DRIVER).unwrap();
        fs::set_permissions(&driver, fs::Permissions::from_mode(0o700)).unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::presence::cargo_presence_before_build"])
            .env("JIN_CARGO_PRESENCE", "1").env("CARGO", driver)
            .env("CARGO_NET_OFFLINE", "true").output().unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }
    for roots in [&["bad", "good"][..], &["unknown"]] {
        let paths: Vec<_> = roots.iter().flat_map(|root| [format!("{root}/Cargo.toml"), format!("{root}/src/lib.rs")]).collect();
        fixture("cargo", &paths.iter().map(String::as_str).collect::<Vec<_>>(), |ctx| {
            let top = ctx.evaluator.top();
            for root in roots {
                fs::create_dir_all(top.join(root).join("src")).unwrap();
                fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname='{root}'\nversion='0.1.0'\n")).unwrap();
                fs::write(top.join(root).join("src/lib.rs"), "#[test] fn t() {}\n").unwrap();
            }
            let mut config = super::config("cargo");
            let runner = &mut config.runners[0];
            runner.roots = roots.iter().map(|&root| root.into()).collect();
            let cargo = Cargo::new(Execution { config: &config, ..ctx }, ctx.tracked);
            cargo.prebuild_cargo(&roots.iter().map(|&root| root.to_owned()).collect::<Vec<_>>());
            let log = fs::read_to_string(format!("{}.log", env::var("CARGO").unwrap())).unwrap();
            for &root in roots {
                let Err(ListingError::Fatal(error)) = cargo.list(&config.runners[0], root) else {
                    panic!("{root}: expected a fatal listing error, log: {log}");
                };
                let dir = top.join(root);
                let calls: Vec<_> = log.lines().filter(|line| line.contains(dir.to_str().unwrap())).collect();
                assert_eq!(calls[0], format!("{} -V", dir.display()), "{log}");
                if root == "bad" {
                    assert_eq!(calls.len(), 1, "{log}");
                    for token in ["4:bad", "tool fault: tool-failed", "cargo -V", "error: toolchain 'nightly-2099-01-01' is not installed"] {
                        assert!(error.contains(token), "{error}");
                    }
                } else {
                    assert_eq!(calls.len(), 2, "{log}");
                    assert!(calls[1].contains(" metadata ") && calls[1].ends_with("/Cargo.toml"), "{log}");
                    assert!(error.contains("metadata") && !error.contains("tool-failed"), "{error}");
                }
            }
        });
    }
}

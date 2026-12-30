// codechi:test rit
use super::{env, fixture, fs, Cargo, Execution, Path, Runner};
use cjin_runner::ListingError;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const DRIVER: &str = r#"#!/bin/sh
bin=${0%/*}
tool=${0##*/}
echo "$PWD $tool $*" >> "$bin/calls"
case "$tool $1" in
    'rustc -vV')
        case "$PWD" in */bad_rustc) echo 'compiler unavailable' >&2; exit 1 ;; esac ;;
    'cargo -V')
        case "$PWD" in
            */bad_cargo) echo 'toolchain unavailable' >&2; exit 1 ;;
            */unknown) echo garbage ;;
            *) echo 'cargo 9.9.9' ;;
        esac
        exit 0 ;;
esac
exec "$bin/real/$tool" "$@"
"#;

#[test]
fn cargo_presence_before_build() {
    let Some(home) = env::var_os("JIN_CARGO_PRESENCE") else {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().canonicalize().unwrap();
        for tool in ["cargo", "rustc"] {
            let driver = bin.join(tool);
            fs::write(&driver, DRIVER).unwrap();
            fs::set_permissions(driver, fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::os::unix::fs::symlink(Path::new(env!("CARGO")).parent().unwrap(), bin.join("real")).unwrap();
        let path = env::var_os("PATH").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::presence::cargo_presence_before_build"])
            .env("PATH", env::join_paths(std::iter::once(bin.clone()).chain(env::split_paths(&path))).unwrap())
            .env("JIN_CARGO_PRESENCE", &bin).env("CARGO", bin.join("cargo"))
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", bin.join("home"))
            .env("CARGO_NET_OFFLINE", "true").output().unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    };
    let log = Path::new(&home).join("calls");
    for (mode, roots) in [
        ("listing", &["bad_cargo", "bad_rustc", "good", "unknown"][..]),
        ("init", &["good"]),
        ("read-only", &["good"]),
    ] {
        fs::write(&log, "").unwrap();
        let paths: Vec<_> = roots.iter().flat_map(|root| [format!("{root}/Cargo.toml"), format!("{root}/src/main.rs")]).collect();
        fixture("cargo", &paths.iter().map(String::as_str).collect::<Vec<_>>(), |ctx| {
            let top = ctx.evaluator.top();
            fs::create_dir(top.join(".cargo")).unwrap();
            let rustc = Path::new(env!("CARGO")).with_file_name("rustc");
            fs::write(top.join(".cargo/config.toml"), format!("[build]\nrustc='{}'\n", rustc.display())).unwrap();
            for root in roots {
                fs::create_dir_all(top.join(root).join("src")).unwrap();
                fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname='{root}'\nversion='0.1.0'\n")).unwrap();
                fs::write(top.join(root).join("src/main.rs"), "fn main() {}\n#[test] fn t() {}\n").unwrap();
            }
            tracer_fake::settle(top, Some(ctx.state));
            let mut config = super::config("cargo");
            config.runners[0].roots = roots.iter().map(|&root| root.into()).collect();
            let runner = &config.runners[0];
            let cargo = Cargo::new(Execution { config: &config, ..ctx });
            let cargo = match mode {
                "init" => cargo.listing_only(),
                "read-only" => cargo.read_only(),
                _ => cargo,
            };
            cargo.prebuild_cargo(&roots.iter().map(|&root| root.to_owned()).collect::<Vec<_>>());
            for &root in roots {
                let listing = cargo.list(runner, root);
                let versions = cargo.tool_versions(runner, Path::new(root));
                let text = fs::read_to_string(&log).unwrap();
                let dir = top.join(root).display().to_string();
                let calls: Vec<_> = text.lines().filter(|line| line.contains(&dir)).collect();
                if mode == "read-only" {
                    let Err(ListingError::Pending { message, tracer_reason: None, .. }) = listing else { panic!("{root}: {text}") };
                    assert!(message.contains(root) && message.contains("Next: cjin prove"), "{message}");
                    assert!(calls[0].contains(" cargo metadata ") && calls[0].contains(" --no-deps "), "{text}");
                    assert_eq!(calls[1], format!("{dir} rustc -vV"), "{text}");
                    assert!(!text.contains(" cargo build "), "{text}");
                    assert_eq!(versions, None);
                    continue;
                }
                assert_eq!(calls[0], format!("{dir} rustc -vV"), "{text}");
                if root != "bad_rustc" {
                    assert_eq!(calls[1], format!("{dir} cargo -V"), "{text}");
                }
                if root.starts_with("bad_") {
                    let Err(ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. }) = listing else { panic!("{root}: {text}") };
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    let (question, count) = if root == "bad_rustc" { ("rustc -vV", 1) } else { ("cargo -V", 2) };
                    assert_eq!(calls.len(), count, "{text}");
                    assert_eq!(met.fault.reason, "tool-failed");
                    assert_eq!(message, met.cause);
                    for token in [root, question] {
                        assert!(met.cause.contains(token), "{message}");
                    }
                    assert_eq!(versions, None);
                    continue;
                }
                assert!(calls[2].contains(" cargo metadata "), "{text}");
                assert!(calls.iter().any(|line| line.contains(" cargo build ")), "{text}");
                assert_eq!(versions.is_some(), root == "good", "{mode}: {root}");
                assert!(!listing.unwrap().tests.is_empty(), "{mode}: {root}");
            }
            let text = fs::read_to_string(&log).unwrap();
            assert_eq!(text.lines().filter(|line| line.ends_with(" rustc -vV")).count(), roots.len(), "{text}");
            let asked = if mode == "read-only" { 0 } else { roots.len() - usize::from(roots.contains(&"bad_rustc")) };
            assert_eq!(text.lines().filter(|line| line.ends_with(" cargo -V")).count(), asked, "{text}");
        });
    }
}

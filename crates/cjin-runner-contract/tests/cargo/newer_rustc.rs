// codechi:test rit
use super::{env, fixture, fs, Cargo, Execution, Path, Runner};
use cjin_store::{History, Live, Observations, Prune, SavedRun};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use store_memory::Memory;

const RUSTC: &str = r#"#!/bin/sh
bin=${0%/*}
if [ "$1" = -vV ]; then
    release=$(cat "$bin/release")
    "$bin/real/rustc" -vV | sed -e "s/^rustc .*/rustc $release/" -e "s/^release: .*/release: $release/"
    exit
fi
exec "$bin/real/rustc" "$@"
"#;

const CARGO: &str = r#"#!/bin/sh
bin=${0%/*}
if [ "$1" = -V ]; then
    echo 'cargo 9.9.9'
    exit 0
fi
exec "$bin/real/cargo" "$@"
"#;

#[test]
fn a_newer_rustc_prunes_the_older_result() {
    let Some(home) = env::var_os("JIN_CARGO_NEWER_RUSTC") else {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().canonicalize().unwrap();
        for (tool, script) in [("cargo", CARGO), ("rustc", RUSTC)] {
            fs::write(bin.join(tool), script).unwrap();
            fs::set_permissions(bin.join(tool), fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::os::unix::fs::symlink(Path::new(env!("CARGO")).parent().unwrap(), bin.join("real")).unwrap();
        let path = env::var_os("PATH").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::newer_rustc::a_newer_rustc_prunes_the_older_result"])
            .env("PATH", env::join_paths(std::iter::once(bin.clone()).chain(env::split_paths(&path))).unwrap())
            .env("JIN_CARGO_NEWER_RUSTC", &bin).env("CARGO", bin.join("cargo"))
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", bin.join("home"))
            .env("CARGO_NET_OFFLINE", "true").output().unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    };
    let release = Path::new(&home).join("release");
    fixture("cargo", &["good/Cargo.toml", "good/src/main.rs"], |ctx| {
        let top = ctx.evaluator.top();
        fs::create_dir(top.join(".cargo")).unwrap();
        let rustc = Path::new(env!("CARGO")).with_file_name("rustc");
        fs::write(top.join(".cargo/config.toml"), format!("[build]\nrustc='{}'\n", rustc.display())).unwrap();
        fs::create_dir_all(top.join("good/src")).unwrap();
        fs::write(top.join("good/Cargo.toml"), "[package]\nname='good'\nversion='0.1.0'\n").unwrap();
        fs::write(top.join("good/src/main.rs"), "fn main() {}\n#[test] fn t() {}\n").unwrap();
        let mut config = super::config("cargo");
        config.runners[0].roots = vec!["good".into()];
        let runner = &config.runners[0];
        let store = Memory::default();
        let mut ids = Vec::new();
        let mut answers = Vec::new();
        for version in ["1.0.0", "2.0.0"] {
            fs::write(&release, version).unwrap();
            let cargo = Cargo::new(Execution { config: &config, ..ctx });
            crate::versions::check_versions(&cargo, runner, Path::new("good"), || {
                cargo.prebuild_cargo(&["good".into()]);
            }, Some(&[("rustc", version), ("cargo", "9.9.9")]));
            let versions = cargo.tool_versions(runner, Path::new("good")).unwrap();
            let run = SavedRun {
                test: "r:good/bin/good::t", key: "code", rows: &[], duration_ms: Some(1), platform: "p", outcome: "pass",
                reason: None, output: version, caller: "test", group: None,
            };
            ids.push(store.save_runs_made_with(&[run], "r", "good", &versions, &[]).unwrap().remove(0));
            answers.push(versions);
        }
        let live = Some(Live { folders: vec![], commits: vec![] });
        let pruned = store.prune_all(&Prune { versions: vec![(("r".into(), "good".into()), answers.remove(1))], live }).unwrap();
        assert_eq!(pruned.results, 1);
        assert_eq!(store.output_for(&ids[0]).unwrap(), None);
        assert_eq!(store.output_for(&ids[1]).unwrap().as_deref(), Some("2.0.0"));
    });
}

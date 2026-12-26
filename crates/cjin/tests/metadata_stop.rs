// codechi:test zit
#![cfg(unix)]
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

use scratch_ting::ScratchTing;
use std::fs;
use throwaway_repo::throwaway_repo;

macro_rules! metadata_failure_row {
    ($(#[$meta:meta])* $name:ident, $option:literal, $exit:literal) => {
        $(#[$meta])*
        #[test]
        fn $name() {
            let repo = throwaway_repo(&[
                ("jin.toml", "levels=['zut','zit']\n[[runner]]\nname='rust'\nkind='cargo'\nroots=['bad','good']\n[[zone]]\nname='packages'\npaths=['bad','good']\n"),
                ("bad/Cargo.toml", "[workspace\n"),
                ("good/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n"),
                ("good/Cargo.lock", "version = 3\n\n[[package]]\nname = 'sample'\nversion = '0.1.0'\n"),
                ("good/src/lib.rs", "pub fn value() -> u8 { 1 }\n"),
                (".gitignore", "target/\n"),
            ]);
            fs::write(repo.path().join("good/src/lib.rs"), "// codechi:test zut\n#[test] fn good_test() {}\n").unwrap();
            let ting = ScratchTing::new();
            let output = ting.cjin().current_dir(repo.path())
                .env("CJIN_CCTING", repo.path().join("not-installed"))
                .env("CARGO", env!("CARGO"))
                .args(["prove", "--level", "zut", $option]).output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some($exit), "stdout={stdout}\nstderr={stderr}");
            assert!(!stdout.contains("tool fault: internal") && !stderr.contains("tool fault: internal"), "{stdout}\n{stderr}");
            if $option == "--plan" {
                assert!(stdout.contains("error: unclosed table, expected `]`"), "{stdout}\n{stderr}");
                assert!(!stdout.contains("bad/Cargo.toml:1"), "{stdout}\n{stderr}");
            } else {
                assert!(stdout.contains("bad/Cargo.toml:1"), "{stdout}\n{stderr}");
            }
            if $option == "--json" {
                let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(value["exit"], 1, "{value}");
                assert!(stdout.contains("bad/Cargo.toml"), "{value}");
                assert_eq!(value["ran"], 1, "{value}");
                assert!(value["tests"].as_array().unwrap().iter().any(|row| {
                    row["test"].as_str().is_some_and(|name| name.contains("good_test"))
                        && row["outcome"] == "pass" && row["answered"] == false
                }), "{value}");
            } else {
                assert!(stdout.contains("not yet known: Cargo could not list the tests of rust:bad"), "{stdout}\n{stderr}");
                assert!(stdout.contains("cjin prove meets it as a failed listing: run cjin prove."), "{stdout}\n{stderr}");
            }
        }
    };
}

metadata_failure_row!(prove_json_reports_metadata_build_stop_and_runs_good_root, "--json", 1);
metadata_failure_row!(#[ignore = "waits core: prove --plan prints no SPEC 9.4 not-yet-known line for a failed cargo metadata (cjin-procedure prove.rs:247)"] prove_plan_reports_metadata_listing_unknown, "--plan", 0);

fn workspace_repo() -> tempfile::TempDir {
    let repo = throwaway_repo(&[
        ("jin.toml", "levels=['zut','zit']\n[[runner]]\nname='rust'\nkind='cargo'\nroots=['bad','good']\n[[zone]]\nname='packages'\npaths=['bad','good']\n"),
        ("bad/Cargo.toml", "[workspace]\nmembers=['member']\nresolver='2'\n"),
        ("bad/Cargo.lock", "version = 3\n\n[[package]]\nname = 'bad_member'\nversion = '0.1.0'\n"),
        ("bad/member/Cargo.toml", "[package]\nname='bad_member'\nversion='0.1.0'\nedition='2021'\n"),
        ("bad/member/src/lib.rs", "// codechi:test zut\n#[test] fn bad_test() {}\n"),
        ("good/Cargo.toml", "[package]\nname='good'\nversion='0.1.0'\nedition='2021'\n"),
        ("good/Cargo.lock", "version = 3\n\n[[package]]\nname = 'good'\nversion = '0.1.0'\n"),
        ("good/src/lib.rs", "// codechi:test zut\n#[test] fn good_test() {}\n"),
        (".gitignore", "target/\n"),
    ]);
    fs::write(repo.path().join("bad/member/src/lib.rs"), "// codechi:test zut\n#[test] fn bad_test() {}\n\n").unwrap();
    fs::write(repo.path().join("good/src/lib.rs"), "// codechi:test zut\n#[test] fn good_test() {}\n\n").unwrap();
    repo
}

fn failing_cargo(dir: &std::path::Path, always: bool) -> std::path::PathBuf {
    let marker = dir.join("metadata-called");
    let condition = if always { "true".to_string() } else {
        format!("[ ! -e '{}' ]", marker.display())
    };
    scratch_ting::write_program(&dir.join("cargo"), &format!(
        "#!/bin/sh\nif [ \"$1\" = metadata ] && {condition}; then\n  : > '{}'\n  echo 'error: fixture cargo metadata failed' >&2\n  exit 101\nfi\nexec '{}' \"$@\"\n",
        marker.display(), env!("CARGO").replace('\'', "'\\''")
    ), "")
}

#[test]
fn failed_metadata_stops_that_root_even_when_its_later_listing_would_pass() {
    let repo = workspace_repo();
    let tools = tempfile::tempdir().unwrap();
    let cargo = failing_cargo(tools.path(), false);
    let ting = ScratchTing::new();
    let output = ting.cjin().current_dir(repo.path()).env("CJIN_CCTING", repo.path().join("not-installed"))
        .env("CARGO", cargo).env("CARGO_NET_OFFLINE", "true")
        .args(["prove", "--level", "zut", "--json"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.contains("error: fixture cargo metadata failed"), "{stdout}\n{stderr}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let tests = value["tests"].as_array().unwrap();
    assert!(tests.iter().any(|row| row["test"].as_str().is_some_and(|s| s.contains("good_test"))
        && row["outcome"] == "pass" && row["answered"] == false), "{value}");
    assert!(!tests.iter().any(|row| row["test"].as_str().is_some_and(|s| s.contains("bad_test"))
        && row["answered"] == false && row["outcome"] != "unproven"), "{value}");
}

#[test]
#[ignore = "waits core: discover_picked answers a root from its stored inventory without calling list, so a failed metadata root's stored tests still run (cjin-discovery lib.rs:69-85)"]
fn failed_metadata_does_not_run_a_previously_stored_inventory() {
    let repo = workspace_repo();
    let tools = tempfile::tempdir().unwrap();
    let ting = ScratchTing::new();
    let run = |cargo: &std::path::Path| ting.cjin().current_dir(repo.path())
        .env("CJIN_CCTING", repo.path().join("not-installed")).env("CARGO", cargo)
        .env("CARGO_NET_OFFLINE", "true").args(["prove", "--level", "zut", "--json"]).output().unwrap();
    let first = run(std::path::Path::new(env!("CARGO")));
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let initial: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    for name in ["bad_test", "good_test"] {
        assert!(initial["tests"].as_array().unwrap().iter().any(|row|
            row["test"].as_str().is_some_and(|s| s.contains(name)) && row["outcome"] == "pass"), "{initial}");
    }
    let output = run(&failing_cargo(tools.path(), true));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.contains("error: fixture cargo metadata failed"), "{stdout}\n{stderr}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(!value["tests"].as_array().unwrap().iter().any(|row|
        row["test"].as_str().is_some_and(|s| s.contains("bad_test")) && row["answered"] == false
            && row["outcome"] != "unproven"), "{value}");
}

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
    ($name:ident, $option:literal, $exit:literal) => {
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
metadata_failure_row!(prove_plan_reports_metadata_listing_unknown, "--plan", 0);

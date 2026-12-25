// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/ready_ting.rs"]
mod ready_ting;

use cjin_under_test::cjin_under_test;
use ready_ting::ready_ting;
use scratch_ting::ScratchTing;
use std::{fs, process::Command};

#[test]
fn tests_for_asks_ting_nothing() {
    for with_store in [true, false] {
        let repo = tempfile::tempdir().unwrap();
        assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success());
        fs::create_dir_all(repo.path().join("sample/src")).unwrap();
        fs::write(repo.path().join("jin.toml"),
            "levels = [\"zut\", \"zit\"]\n[[runner]]\nname = \"rust\"\nkind = \"cargo\"\nroots = [\"sample\"]\n").unwrap();
        fs::write(repo.path().join("sample/Cargo.toml"), "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        fs::write(repo.path().join("sample/Cargo.lock"), "version = 3\n\n[[package]]\nname = \"sample\"\nversion = \"0.1.0\"\n").unwrap();
        fs::write(repo.path().join("sample/src/lib.rs"),
            "pub fn one() -> u8 { 1 }\n#[cfg(test)] mod tests { #[test] fn one_is_one() { assert_eq!(super::one(), 1); } }\n").unwrap();
        assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
        assert!(Command::new("git").current_dir(repo.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
            .status().unwrap().success());
        let ting = if with_store { ScratchTing::new() } else { ScratchTing::marking() };
        if with_store {
            ready_ting(&ting);
            let proof = cjin_under_test(&ting.cjin()).current_dir(repo.path())
                .env("CCTING_STATE_DIR", ting.ting_state())
                .args(["prove", "--level", "zut", "--full", "--because", "seed the store"]).output().unwrap();
            assert_eq!(proof.status.code(), Some(0), "{proof:?}");
            ting.mark();
        }
        let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
            .env("CCTING_STATE_DIR", ting.ting_state()).args(["tests-for", "sample/src/lib.rs"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "with_store={with_store}: {out:?}");
        assert_eq!(ting.marker(), None, "with_store={with_store}: {out:?}");
        if with_store {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stdout.split_whitespace().any(|token| token == "rust:sample/unit/sample::tests::one_is_one"), "{out:?}");
            assert!(!stdout.contains("left out") && !stderr.contains("left out"), "{out:?}");
        }
    }
}

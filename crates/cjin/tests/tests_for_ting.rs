// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use std::{fs, process::Command};

#[test]
fn tests_for_with_a_store_asks_ting_nothing() {
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success());
    fs::create_dir_all(repo.path().join("sample/src")).unwrap();
    fs::write(repo.path().join("jin.toml"),
        "levels = [\"zut\", \"zit\"]\n[[runner]]\nname = \"rust\"\nkind = \"cargo\"\nroots = [\"sample\"]\n").unwrap();
    fs::write(repo.path().join("sample/Cargo.toml"), "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(repo.path().join("sample/src/lib.rs"),
        "pub fn one() -> u8 { 1 }\n#[cfg(test)] mod tests { #[test] fn one_is_one() { assert_eq!(super::one(), 1); } }\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path()).args(["add", "."]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let ting = ScratchTing::marking();
    let proof = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state()).args(["prove", "--level", "zut", "--full", "--because", "seed the store"]).output().unwrap();
    assert_eq!(proof.status.code(), Some(0), "{proof:?}");
    fs::remove_file(ting.ting_state().parent().unwrap().join("marker")).unwrap();
    let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state()).args(["tests-for", "sample/src/lib.rs"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("no store yet in this folder"), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("sample/src/lib.rs: its tests are not placed yet"), "{out:?}");
    assert_eq!(ting.marker(), None, "{out:?}");
}

// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use std::{fs, process::Command};

#[test]
fn help_never_asks_ting_or_creates_state() {
    for verb in ["prove", "proven", "tests-for", "forget", "new-test", "init", "show", "version", "help"] {
        for flag in ["--help", "-h"] {
            let repo = tempfile::tempdir().unwrap();
            assert!(Command::new("git").current_dir(repo.path()).args(["init", "-q"]).status().unwrap().success(), "{verb} {flag}");
            fs::write(repo.path().join("file.txt"), "one file\n").unwrap();
            assert!(Command::new("git").current_dir(repo.path()).args(["add", "file.txt"]).status().unwrap().success(), "{verb} {flag}");
            assert!(Command::new("git").current_dir(repo.path())
                .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
                .status().unwrap().success(), "{verb} {flag}");
            let ting = ScratchTing::marking();
            let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
                .env("CCTING_STATE_DIR", ting.ting_state()).args([verb, flag]).output().unwrap();
            let expected = if matches!(verb, "version" | "help") { format!("cjin {}", env!("CARGO_PKG_VERSION")) } else { format!("cjin {verb}") };
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert_eq!(out.status.code(), Some(0), "{verb} {flag}: {out:?}");
            assert!(stdout.lines().next().is_some_and(|line| line.starts_with(&expected)), "{verb} {flag}: {out:?}");
            assert_eq!(ting.marker(), None, "{verb} {flag}");
            assert!(fs::read_dir(ting.jin_state()).unwrap().next().is_none(), "{verb} {flag}: jin state is not empty");
            assert!(fs::read_dir(ting.ting_state()).unwrap().next().is_none(), "{verb} {flag}: ting state is not empty");
        }
    }
}

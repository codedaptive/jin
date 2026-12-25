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
    let mut violations = Vec::new();
    for verb in ["prove", "proven", "tests-for", "forget", "new-test", "init", "show", "prune", "version", "help"] {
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
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert_eq!(out.status.code(), Some(0), "{verb} {flag}: {out:?}");
            let first = stdout.lines().next().unwrap_or_default();
            if matches!(verb, "version" | "help") {
                assert!(first.starts_with(&format!("cjin {}", env!("CARGO_PKG_VERSION"))), "{verb} {flag}: {out:?}");
            } else {
                let words: Vec<_> = first.split(|c: char| c.is_whitespace() || c == ':').filter(|word| !word.is_empty()).collect();
                assert_eq!(words.first().copied(), Some("cjin"), "{verb} {flag}: {out:?}");
                assert_eq!(words.get(1).copied(), Some(verb), "{verb} {flag}: {out:?}");
            }
            for word in ["rule ", "ruling "] {
                if stdout.match_indices(word).any(|(at, _)| stdout[at + word.len()..].starts_with(|c: char| c.is_ascii_digit())) {
                    violations.push(format!("{verb} {flag}: {word} followed by a digit"));
                }
            }
            assert_eq!(ting.marker(), None, "{verb} {flag}");
            assert!(fs::read_dir(ting.jin_state()).unwrap().next().is_none(), "{verb} {flag}: jin state is not empty");
            assert!(fs::read_dir(ting.ting_state()).unwrap().next().is_none(), "{verb} {flag}: ting state is not empty");
        }
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

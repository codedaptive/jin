// codechi:test rit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

fn git(top: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=F", "-c", "user.email=f@example.invalid"])
        .args(args)
        .current_dir(top)
        .output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn is_ancestor_answers_head_and_its_ancestors_only() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().to_path_buf();
    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "first"]);
    git(&top, &["commit", "--allow-empty", "-qm", "second"]);
    git(&top, &["branch", "side", "HEAD~1"]);
    git(&top, &["checkout", "-q", "side"]);
    git(&top, &["commit", "--allow-empty", "-qm", "aside"]);
    let side = git(&top, &["rev-parse", "HEAD"]);
    git(&top, &["checkout", "-q", "main"]);
    let current = git(&top, &["rev-parse", "HEAD"]);
    let prior = git(&top, &["rev-parse", "--short", "HEAD~1"]);
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    let fake = repo_fake::Ancestors(
        repo_fake::Fake(Files::default(), FileStates::default(), Default::default()),
        BTreeSet::from([current.clone(), prior.clone()]),
    );
    for (name, repo) in [("Git", &Git as &dyn Repository), ("Ancestors", &fake as &dyn Repository)] {
        for (commit, expected, row) in [
            (current.as_str(), true, "HEAD itself"),
            (prior.as_str(), true, "an ancestor, short sha"),
            (side.as_str(), false, "another branch"),
            (unknown, false, "unknown sha"),
        ] {
            assert_eq!(repo.is_ancestor(&top, commit), Ok(expected), "{name}: {row}");
        }
    }
}

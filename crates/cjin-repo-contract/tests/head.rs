// codechi:test rit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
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
fn head_is_the_commit_head_names() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("main");
    let linked = dir.path().join("linked worktree");
    std::fs::create_dir(&top).unwrap();
    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "first"]);
    git(&top, &["commit", "--allow-empty", "-qm", "second"]);
    let current = git(&top, &["rev-parse", "HEAD"]);
    let prior = git(&top, &["rev-parse", "HEAD~1"]);
    git(&top, &["worktree", "add", "-q", "--detach", linked.to_str().unwrap(), "HEAD~1"]);
    let fake = repo_fake::Headed(
        repo_fake::Fake(Files::default(), FileStates::default(), Default::default()),
        current.clone(),
    );
    for (name, repo, folder, expected) in [
        ("Git main", &Git as &dyn Repository, top.as_path(), &current),
        ("Headed main", &fake as &dyn Repository, top.as_path(), &current),
        ("Git linked", &Git as &dyn Repository, linked.as_path(), &prior),
    ] {
        assert_eq!(repo.head(folder).unwrap(), Some(expected.clone()), "{name}");
    }
}

#[test]
fn head_without_a_commit_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    let plain = dir.path().join("plain");
    std::fs::create_dir(&empty).unwrap();
    std::fs::create_dir(&plain).unwrap();
    git(&empty, &["init", "-q"]);
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    for (name, repo, folder) in [
        ("Git empty", &Git as &dyn Repository, empty.as_path()),
        ("Fake empty", &fake as &dyn Repository, empty.as_path()),
        ("Git plain", &Git as &dyn Repository, plain.as_path()),
        ("Fake plain", &fake as &dyn Repository, plain.as_path()),
    ] {
        assert_eq!(repo.head(folder).unwrap(), None, "{name}");
    }
}

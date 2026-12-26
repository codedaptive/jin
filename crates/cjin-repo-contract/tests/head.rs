// codechi:test rit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use std::collections::BTreeSet;
mod common;
use common::git;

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
    let missing = dir.path().join("missing");
    std::fs::create_dir(&empty).unwrap();
    std::fs::create_dir(&missing).unwrap();
    git(&empty, &["init", "-q"]);
    git(&missing, &["init", "-q", "-b", "main", "--ref-format=files"]);
    git(&missing, &["commit", "--allow-empty", "-qm", "first"]);
    std::fs::write(missing.join(".git/refs/heads/main"), "0123456789abcdef0123456789abcdef01234567\n").unwrap();
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    for (name, repo, folder) in [
        ("Git empty", &Git as &dyn Repository, empty.as_path()),
        ("Git missing commit", &Git as &dyn Repository, missing.as_path()),
        ("Fake empty", &fake as &dyn Repository, empty.as_path()),
    ] {
        assert_eq!(repo.head(folder).unwrap(), None, "{name}");
    }
}

#[test]
fn head_read_that_git_fails_is_an_error_naming_git() {
    const FAULT: &str = "git rev-parse --verify --quiet --end-of-options HEAD^{commit}: fatal: not a git repository (or any of the parent directories): .git";
    let dir = tempfile::tempdir().unwrap();
    let fault = RunFault::Failed(FAULT.to_owned());
    let failed = repo_fake::Fake::failed_read(fault.clone());
    let ancestors = repo_fake::Ancestors(repo_fake::Fake::failed_read(fault.clone()), BTreeSet::new());
    for (name, repo, folder) in [
        ("Git plain", &Git as &dyn Repository, dir.path()),
        ("Fake failed read", &failed, dir.path()),
        ("Ancestors failed read", &ancestors, dir.path()),
    ] {
        let error = repo.head(folder).expect_err(name);
        assert!(matches!(&error, RunFault::Failed(text) if text.starts_with("git rev-parse")), "{name}: {error:?}");
        if name != "Git plain" {
            assert_eq!(error, fault, "{name}");
        }
    }
}

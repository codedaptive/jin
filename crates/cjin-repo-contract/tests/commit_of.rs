// codechi:test rit
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_repo_git::Git;
use cjin_runner::{ended_by_stop, request_stop};
use std::collections::BTreeSet;
mod common;
use common::git;

#[test]
fn commit_of_answers_a_commit_no_commit_a_fault_or_the_stop() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("repo");
    let plain = dir.path().join("plain");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&plain).unwrap();
    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "first"]);
    git(&top, &["commit", "--allow-empty", "-qm", "second"]);
    let current = git(&top, &["rev-parse", "HEAD"]);
    let prior = git(&top, &["rev-parse", "HEAD~1"]);
    let short = git(&top, &["rev-parse", "--short", "HEAD~1"]);
    let tree = git(&top, &["rev-parse", "HEAD^{tree}"]);
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    let headed = repo_fake::Headed(
        repo_fake::Fake(Files::default(), FileStates::default(), Default::default()),
        current.clone(),
    );
    let ancestors = repo_fake::Ancestors(
        repo_fake::Fake(Files::default(), FileStates::default(), Default::default()),
        BTreeSet::new(),
    );
    let repos: [(&str, &dyn Repository); 4] = [
        ("Git", &Git),
        ("Fake", &fake),
        ("Headed", &headed),
        ("Ancestors", &ancestors),
    ];
    for (row, repo, rev, expected) in [
        ("Git HEAD", &Git as &dyn Repository, "HEAD", &current),
        ("Git main~1", &Git as &dyn Repository, "main~1", &prior),
        ("Git short sha", &Git as &dyn Repository, short.as_str(), &prior),
        ("Headed HEAD", &headed as &dyn Repository, "HEAD", &current),
    ] {
        assert_eq!(repo.commit_of(&top, rev), CommitAnswer::Commit(expected.clone()), "{row}");
    }
    for (name, repo) in repos {
        for (row, rev) in [("unknown name", "no-such-name"), ("tree", tree.as_str())] {
            assert_eq!(repo.commit_of(&top, rev), CommitAnswer::NoCommit, "{name}: {row}");
        }
    }
    assert_eq!(Git.commit_of(&top, "--all"), CommitAnswer::NoCommit, "Git: option-looking revision");
    match Git.commit_of(&plain, "HEAD") {
        CommitAnswer::Fault(text) => {
            assert!(text.contains("not a git repository"), "Git: plain folder: {text}");
            assert!(!ended_by_stop(&text), "Git: plain folder: {text}");
        }
        answer => panic!("Git: plain folder: {answer:?}"),
    }
    const FAULT: &str = "git rev-parse --verify --quiet --end-of-options HEAD^{commit}: fatal: not a git repository (or any of the parent directories): .git";
    let failed = repo_fake::Fake::failed_read(FAULT.to_owned());
    let failed_ancestors = repo_fake::Ancestors(repo_fake::Fake::failed_read(FAULT.to_owned()), BTreeSet::new());
    for (name, repo) in [
        ("Fake failed read", &failed as &dyn Repository),
        ("Ancestors failed read", &failed_ancestors as &dyn Repository),
    ] {
        assert_eq!(repo.commit_of(&top, "HEAD"), CommitAnswer::Fault(FAULT.to_owned()), "{name}");
    }
    request_stop();
    for (name, repo) in repos {
        match repo.commit_of(&top, "HEAD") {
            CommitAnswer::Fault(text) => {
                assert!(ended_by_stop(&text), "{name}: stop: {text}");
                if name != "Git" {
                    assert_eq!(text, "a git read was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", "{name}: stop");
                }
            }
            answer => panic!("{name}: stop: {answer:?}"),
        }
    }
}

// codechi:test rit
use cjin_repo::{FileStates, Files, LiveSet, Repository};
use cjin_repo_git::{worktree_top, Git};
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
fn live_set_contains_existing_worktrees_and_local_branch_tips() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    std::fs::create_dir(&real).unwrap();
    #[cfg(unix)]
    let top = {
        let link = dir.path().join("linked parent");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        link
    };
    #[cfg(not(unix))]
    let top = real;
    let linked = dir.path().join("feature worktree");
    let missing = dir.path().join("missing worktree");
    let detached = dir.path().join("detached worktree");

    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "unreferenced by branches"]);
    git(&top, &["tag", "kept-tag"]);
    let tagged = git(&top, &["rev-parse", "HEAD"]);
    git(&top, &["update-ref", "refs/remotes/origin/x", &tagged]);
    git(&top, &["commit", "--allow-empty", "-qm", "main tip"]);
    git(&top, &["worktree", "add", "-q", "-b", "feature", linked.to_str().unwrap()]);
    git(&linked, &["commit", "--allow-empty", "-qm", "feature tip"]);
    git(&top, &["worktree", "add", "-q", "--detach", missing.to_str().unwrap(), "main"]);
    std::fs::remove_dir_all(&missing).unwrap();
    git(&top, &["worktree", "add", "-q", "--detach", detached.to_str().unwrap(), &tagged]);

    let expected = LiveSet {
        folders: [worktree_top(&top).unwrap(), worktree_top(&linked).unwrap(), worktree_top(&detached).unwrap()].into(),
        commits: [git(&top, &["rev-parse", "main"]), git(&top, &["rev-parse", "feature"])].into(),
    };
    for from in [&top, &linked] {
        assert_eq!(Git.live_set(from).unwrap(), Some(expected.clone()), "from {}", from.display());
    }
}

#[test]
fn live_set_outside_a_repository_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    for (name, repo) in [("Git", &Git as &dyn Repository), ("Fake", &fake as &dyn Repository)] {
        assert_eq!(repo.live_set(dir.path()).unwrap(), None, "{name}");
    }
}

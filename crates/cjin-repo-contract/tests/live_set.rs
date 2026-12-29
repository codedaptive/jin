// codechi:test rit
use cjin_repo::{FileStates, Files, LiveSet, Repository};
use cjin_repo_git::{worktree_top, Git};
mod common;
use common::git;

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
    #[cfg(windows)]
    let expected_spelling: std::collections::BTreeSet<std::ffi::OsString> = {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let unc = r"\\?\UNC\".encode_utf16().collect::<Vec<_>>();
        let verbatim = r"\\?\".encode_utf16().collect::<Vec<_>>();
        [&top, &linked, &detached].into_iter().map(|path| {
            let canonical = path.canonicalize().unwrap();
            let wide = canonical.as_os_str().encode_wide().collect::<Vec<_>>();
            let plain = if let Some(rest) = wide.strip_prefix(unc.as_slice()) {
                r"\\".encode_utf16().chain(rest.iter().copied()).collect::<Vec<_>>()
            } else if let Some(rest) = wide.strip_prefix(verbatim.as_slice()) {
                rest.to_vec()
            } else {
                wide
            };
            std::ffi::OsString::from_wide(&plain)
        }).collect()
    };
    for from in [&top, &linked] {
        let answer = Git.live_set(from).unwrap();
        assert_eq!(answer, Some(expected.clone()), "from {}", from.display());
        #[cfg(windows)]
        assert_eq!(
            answer.unwrap().folders.into_iter().map(|path| path.into_os_string()).collect::<std::collections::BTreeSet<_>>(),
            expected_spelling,
            "from {}", from.display()
        );
    }
}

#[cfg(unix)]
#[test]
fn live_set_keeps_worktree_beneath_unsearchable_parent() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("repo");
    let parent = dir.path().join("locked");
    let linked = parent.join("tree");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&parent).unwrap();
    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "initial"]);
    git(&top, &["worktree", "add", "-q", "--detach", linked.to_str().unwrap()]);
    let listing = git(&top, &["worktree", "list", "--porcelain"]);
    let expected = listing.lines().filter_map(|line| line.strip_prefix("worktree "))
        .find(|path| path.ends_with("/locked/tree")).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o000)).unwrap();
    let answer = Git.live_set(&top);
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(answer.unwrap().unwrap().folders.contains(std::path::Path::new(expected)), "listed worktree {expected}");
}

#[cfg(unix)]
#[test]
fn live_set_drops_worktree_whose_link_reaches_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("repo");
    let dangling = dir.path().join("dangling-worktree");
    std::fs::create_dir(&top).unwrap();
    git(&top, &["init", "-q", "-b", "main"]);
    git(&top, &["commit", "--allow-empty", "-qm", "initial"]);
    git(&top, &["worktree", "add", "-q", "--detach", dangling.to_str().unwrap()]);
    std::fs::remove_dir_all(&dangling).unwrap();
    std::os::unix::fs::symlink(dir.path().join("nowhere"), &dangling).unwrap();

    let listing = git(&top, &["worktree", "list", "--porcelain"]);
    assert!(listing.lines().filter_map(|line| line.strip_prefix("worktree "))
        .any(|path| path.ends_with("/dangling-worktree")));
    let answer = Git.live_set(&top).unwrap().unwrap();
    assert!(answer.folders.contains(&worktree_top(&top).unwrap()));
    assert!(!answer.folders.iter().any(|path| path.ends_with("dangling-worktree")));
}

#[test]
fn live_set_outside_a_repository_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), Default::default());
    for (name, repo) in [("Git", &Git as &dyn Repository), ("Fake", &fake as &dyn Repository)] {
        assert_eq!(repo.live_set(dir.path()).unwrap(), None, "{name}");
    }
}

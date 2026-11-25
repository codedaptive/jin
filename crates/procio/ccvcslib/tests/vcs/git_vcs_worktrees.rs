//! `GitVcs` against real git, questions 7 and 8 and `hooks_dir`: a working copy's root, the store it shares with
//! a linked worktree, the siblings sharing it, and where its hooks live.

use std::path::PathBuf;

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError};

use crate::git_fixture::git_out;

#[test]
fn working_copy_root_from_a_subfolder() {
    let tmp = TempDir::new("vcs-root");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().working_copy_root(&repo.join("src/deep/sub")), Ok(repo.clone()));
    assert_eq!(GitVcs::default().working_copy_root(&tmp.path), Err(VcsError::NotAWorkingCopy));

    #[cfg(unix)]
    for name in [" lead", "trail ", "  both  "] {
        let repo = init_repo(&tmp.join(name));
        let sub = repo.join("src/deep/sub");
        let vcs = GitVcs::default();
        assert_eq!(vcs.working_copy_root(&sub), Ok(repo.clone()), "{name:?}");
        assert_eq!(
            vcs.shared_store(&sub).unwrap().canonicalize().unwrap(),
            repo.join(".git").canonicalize().unwrap(),
            "{name:?}"
        );
    }
}

#[test]
fn a_checkout_and_its_linked_worktree_share_one_store() {
    let tmp = TempDir::new("vcs-shared-store");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let vcs = GitVcs::default();
    assert_eq!(vcs.shared_store(&repo), Ok(repo.join(".git")));
    assert_eq!(vcs.shared_store(&wt), Ok(repo.join(".git")));
    assert_eq!(vcs.shared_store(&tmp.path), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn sibling_working_copies_list_each_with_its_revision() {
    let tmp = TempDir::new("vcs-siblings");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    std::fs::write(wt.join("only-in-wt.ts"), "w\n").unwrap();
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-q", "-m", "wt"]);
    let (main, side) = (git_out(&repo, &["rev-parse", "HEAD"]), git_out(&wt, &["rev-parse", "HEAD"]));
    assert_ne!(main, side);
    let expected = vec![
        SiblingWorkingCopy { root: repo.clone(), revision: Some(Revision(main)) },
        SiblingWorkingCopy { root: wt.clone(), revision: Some(Revision(side)) },
    ];
    assert_eq!(GitVcs::default().sibling_working_copies(&wt), Ok(expected));
}

#[test]
fn hooks_dir_is_the_shared_hooks_folder_or_core_hooks_path() {
    let tmp = TempDir::new("vcs-hooks");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let vcs = GitVcs::default();
    let hooks = repo.join(".git/hooks");
    assert_eq!(vcs.hooks_dir(&repo), Ok(hooks.clone()));
    assert_eq!(vcs.hooks_dir(&wt), Ok(hooks.clone()), "a linked worktree uses the shared hooks");
    // From a subfolder git answers relative to it; the joined path names the same folder.
    let from_sub = vcs.hooks_dir(&repo.join("src")).unwrap();
    assert_eq!(from_sub.canonicalize().unwrap(), hooks.canonicalize().unwrap());
    let custom: PathBuf = tmp.join("custom-hooks");
    git(&repo, &["config", "core.hooksPath", custom.to_str().unwrap()]);
    assert_eq!(vcs.hooks_dir(&repo), Ok(custom));
}

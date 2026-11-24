//! A detached, shared working copy at a named revision.

use std::fs;
use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{init_repo, TempDir};

#[test]
fn make_working_copy_at_checks_out_only_the_revision_and_shares_objects() {
    let tmp = TempDir::new("working-copy-at");
    let repo = init_repo(&tmp.join("repo"));
    let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("later"), "later\n").unwrap();
    commit_all(&repo, "later");
    fs::write(repo.join("untracked"), "untracked\n").unwrap();
    let into = tmp.join("copy");
    assert_eq!(GitVcs::default().make_working_copy_at(&repo, &revision, &into), Ok(()));
    assert_eq!(fs::read(into.join("README.md")).unwrap(), b"# fixture\n");
    assert_eq!(fs::read(into.join("src/deep/sub/leaf.ts")).unwrap(), b"export const leaf = 1;\n");
    assert!(!into.join("later").exists());
    assert!(!into.join("untracked").exists());
    assert_eq!(git_out(&into, &["rev-parse", "HEAD"]), revision.0);
    assert_eq!(git_out(&into, &["rev-parse", "--abbrev-ref", "HEAD"]), "HEAD");
    assert!(into.join(".git/objects/info/alternates").is_file());
}

#[test]
fn make_working_copy_at_rejects_an_existing_destination_unchanged() {
    let tmp = TempDir::new("working-copy-existing");
    let repo = init_repo(&tmp.join("repo"));
    let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let into = tmp.join("existing");
    fs::create_dir(&into).unwrap();
    fs::write(into.join("keep"), "untouched").unwrap();
    assert!(matches!(GitVcs::default().make_working_copy_at(&repo, &revision, &into), Err(VcsError::Failed(_))));
    assert_eq!(fs::read_dir(&into).unwrap().count(), 1);
    assert_eq!(fs::read(into.join("keep")).unwrap(), b"untouched");
}

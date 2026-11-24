//! `GitVcs` against real git, questions 1, 2 and 9: the revision checked out, the paths that differ between two
//! revisions, and how many revisions lie on either side of two. Expected answers come from plain git on the same
//! fixture (`init_repo`: README.md and src/deep/sub/leaf.ts) or are written out by hand.

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{ChangeKind, ChangedPath, GitVcs, Revision, Vcs, VcsError};

use crate::git_fixture::{commit_all, git_out};

fn changed(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

#[test]
fn revision_is_the_checked_out_commit_and_none_outside_a_working_copy() {
    let tmp = TempDir::new("vcs-revision");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(GitVcs::default().revision(&repo), Ok(Revision(head.clone())));
    assert_eq!(GitVcs::default().revision(&repo.join("src/deep")), Ok(Revision(head)), "from a subfolder");
    assert_eq!(GitVcs::default().revision(&tmp.path), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn changed_between_names_an_add_a_change_and_a_delete() {
    let tmp = TempDir::new("vcs-changed");
    let repo = init_repo(&tmp.join("repo"));
    let from = git_out(&repo, &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("new.ts"), "export const n = 1;\n").unwrap();
    std::fs::write(repo.join("README.md"), "# changed\n").unwrap();
    std::fs::remove_file(repo.join("src/deep/sub/leaf.ts")).unwrap();
    let to = commit_all(&repo, "add, change, delete");
    // Asked from a subfolder: the paths are still relative to the working copy's root.
    let found = GitVcs::default().changed_between(&repo.join("src"), &Revision(from), &Revision(to)).unwrap();
    assert_eq!(
        found,
        [
            changed("README.md", ChangeKind::Changed),
            changed("new.ts", ChangeKind::Added),
            changed("src/deep/sub/leaf.ts", ChangeKind::Deleted),
        ]
    );
}

#[test]
fn revision_distance_counts_both_sides_of_a_fork() {
    let tmp = TempDir::new("vcs-distance");
    let repo = init_repo(&tmp.join("repo"));
    let base = git_out(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    std::fs::write(repo.join("side1.ts"), "1\n").unwrap();
    commit_all(&repo, "side 1");
    std::fs::write(repo.join("side2.ts"), "2\n").unwrap();
    let side = commit_all(&repo, "side 2");
    git(&repo, &["checkout", "-q", "-"]);
    std::fs::write(repo.join("main1.ts"), "m\n").unwrap();
    let main = commit_all(&repo, "main 1");
    let distance =
        |a: &str, b: &str| GitVcs::default().revision_distance(&repo, &Revision(a.into()), &Revision(b.into()));
    assert_eq!(distance(&main, &side), Ok(3), "one on main's side, two on side's");
    assert_eq!(distance(&base, &side), Ok(2));
    assert_eq!(distance(&side, &side), Ok(0));
}

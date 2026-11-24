//! Revision listings and stored bytes from real repositories.

use std::fs;

use ccvcslib::{GitVcs, Revision, RevisionEntry, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn files_at_revision_lists_the_whole_tree_at_each_revision() {
    let tmp = TempDir::new("revision-entries");
    let repo = init_repo(&tmp.join("repo"));
    let old = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("binary"), b"a\0b\n").unwrap();
    init_repo(&repo.join("nested"));
    git(&repo, &["add", "nested"]);
    #[cfg(unix)]
    std::os::unix::fs::symlink("README.md", repo.join("link")).unwrap();
    let new = Revision(commit_all(&repo, "new entries"));
    let entry = |rev: &Revision, mode: &str, path: &str| RevisionEntry {
        mode: mode.into(), id: git_out(&repo, &["rev-parse", &format!("{}:{path}", rev.0)]), path: path.into(),
    };
    let old_entries = vec![entry(&old, "100644", "README.md"), entry(&old, "100644", "src/deep/sub/leaf.ts")];
    let mut new_entries = vec![entry(&new, "100644", "README.md"), entry(&new, "100644", "binary")];
    #[cfg(unix)]
    new_entries.push(entry(&new, "120000", "link"));
    new_entries.extend([entry(&new, "160000", "nested"), entry(&new, "100644", "src/deep/sub/leaf.ts")]);
    for (revision, expected) in [(&old, old_entries), (&new, new_entries)] {
        assert_eq!(GitVcs::default().files_at_revision(&repo.join("src"), revision), Ok(expected), "{}", revision.0);
    }
}

#[test]
fn stored_contents_reads_ordered_repeated_binary_objects_and_missing_objects() {
    let tmp = TempDir::new("stored-contents");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("binary"), b"a\0b\nend\n").unwrap();
    commit_all(&repo, "binary");
    let binary = git_out(&repo, &["rev-parse", "HEAD:binary"]);
    let readme = git_out(&repo, &["rev-parse", "HEAD:README.md"]);
    assert_eq!(GitVcs::default().stored_contents(&repo, &[binary.clone(), readme, binary]),
        Ok(vec![b"a\0b\nend\n".to_vec(), b"# fixture\n".to_vec(), b"a\0b\nend\n".to_vec()]));
    assert!(matches!(GitVcs::default().stored_contents(&repo, &["0000000000000000000000000000000000000001".into()]), Err(VcsError::Failed(_))));
}

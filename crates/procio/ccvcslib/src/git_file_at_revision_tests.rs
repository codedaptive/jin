use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn file_at_revision_rejects_invalid_revisions_before_git_runs() {
    for revision in ["", "abc", "HEAD", "abcdg", "--all", &"a".repeat(65)] {
        assert_eq!(
            GitVcs::default().file_at_revision(Path::new("/nonexistent-vcs-file-at-revision"), &Revision(revision.into()), "file.txt"),
            Err(VcsError::Failed("not a revision id".into()))
        );
    }
}

#[test]
fn file_at_revision_rejects_option_like_path_before_git_runs() {
    for revision in ["abcd".to_string(), "A".repeat(64)] {
        assert_eq!(
            GitVcs::default().file_at_revision(Path::new("/nonexistent-vcs-file-at-revision"), &Revision(revision), "-file.txt"),
            Ok(None)
        );
    }
}

#[test]
fn file_at_revision_checks_revision_before_option_like_path() {
    assert_eq!(
        GitVcs::default().file_at_revision(Path::new("/nonexistent-vcs-file-at-revision"), &Revision("HEAD".into()), "-file.txt"),
        Err(VcsError::Failed("not a revision id".into()))
    );
}

use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn copy_repository_at_rejects_invalid_revisions_before_git_runs() {
    for revision in ["", "abc", "HEAD", "abcdg", "--all", &"a".repeat(65)] {
        assert_eq!(
            GitVcs::default().copy_repository_at(
                Path::new("/nonexistent-vcs-copy-repository-at"),
                &Revision(revision.into()),
                Path::new("/nonexistent-vcs-copy-repository-at/copy"),
            ),
            Err(VcsError::Failed("not a revision id".into())),
            "{revision}"
        );
    }
}

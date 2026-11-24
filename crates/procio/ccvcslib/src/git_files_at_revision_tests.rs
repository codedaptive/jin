use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn files_at_revision_rejects_invalid_revisions_before_git_runs() {
    for revision in ["", "abc", "HEAD", "abcdg", "--all", "HEAD:src", &"a".repeat(65)] {
        assert_eq!(
            GitVcs::default().files_at_revision(Path::new("/nonexistent-vcs-files-at-revision"), &Revision(revision.into())),
            Err(VcsError::Failed("not a revision id".into())),
            "{revision}"
        );
    }
}

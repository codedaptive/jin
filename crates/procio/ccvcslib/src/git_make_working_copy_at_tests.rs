use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn make_working_copy_at_rejects_invalid_revisions_before_git_runs() {
    for revision in ["", "abc", "HEAD", "abcdg", "--all", &"a".repeat(65)] {
        assert_eq!(
            GitVcs::default().make_working_copy_at(
                Path::new("/nonexistent-vcs-working-copy-at"),
                &Revision(revision.into()),
                Path::new("/nonexistent-vcs-working-copy-at/copy"),
            ),
            Err(VcsError::Failed("not a revision id".into())),
            "{revision}"
        );
    }
}

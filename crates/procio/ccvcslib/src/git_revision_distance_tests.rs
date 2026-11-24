use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn invalid_first_revision_is_refused_before_git_runs() {
    for a in ["--all", "abc", "abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234567890"] {
        assert_eq!(
            GitVcs::default().revision_distance(Path::new("."), &Revision(a.into()), &Revision("abcd".into())),
            Err(VcsError::Failed("not a revision id".to_string()))
        );
    }
}

#[test]
fn invalid_second_revision_is_refused_before_git_runs() {
    for b in ["HEAD", "abc", "abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234567890"] {
        assert_eq!(
            GitVcs::default().revision_distance(Path::new("."), &Revision("abcd".into()), &Revision(b.into())),
            Err(VcsError::Failed("not a revision id".to_string()))
        );
    }
}

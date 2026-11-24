use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

fn changed_between(from: &str, to: &str) -> Result<Vec<crate::ChangedPath>, VcsError> {
    GitVcs::default().changed_between(Path::new("."), &Revision(from.into()), &Revision(to.into()))
}

#[test]
fn a_bad_from_is_refused_before_git_runs() {
    assert_eq!(changed_between("--all", "abcd"), Err(VcsError::Failed("not a revision id".to_string())));
}

#[test]
fn a_bad_to_is_refused_before_git_runs() {
    assert_eq!(changed_between("abcd", "HEAD"), Err(VcsError::Failed("not a revision id".to_string())));
}

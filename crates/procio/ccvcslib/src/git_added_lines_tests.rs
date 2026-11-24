use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

#[test]
fn added_lines_refuses_a_non_id_base_before_git_runs() {
    let absent = Path::new("/nonexistent-vcs-added-lines");
    for base in ["", "abc", "HEAD", "--all", "main~1", &"a".repeat(65)] {
        assert_eq!(
            GitVcs::default().added_lines(absent, &Revision(base.into()), &["file.txt".into()]),
            Err(VcsError::Failed("not a revision id".into())),
            "{base}"
        );
    }
}

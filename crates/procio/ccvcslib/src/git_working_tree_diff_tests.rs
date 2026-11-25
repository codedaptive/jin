use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

/// On a folder that does not exist a git run would be Unavailable or another error, so exactly this Failed means
/// git never ran.
#[test]
fn working_tree_diff_refuses_a_non_id_base_before_git_runs() {
    let absent = Path::new("/nonexistent-vcs-working-tree-diff");
    for base in ["HEAD", "-x", "", "abc", "main..HEAD"] {
        assert_eq!(
            GitVcs::default().working_tree_diff(absent, &Revision(base.into())),
            Err(VcsError::Failed("not a revision id".into())),
            "{base}"
        );
    }
}

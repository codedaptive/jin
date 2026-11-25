use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

/// On a folder that does not exist a git run would be Unavailable, so a Failed here was refused before git ran.
#[test]
fn record_nested_repository_refuses_before_git_runs() {
    let id = "a".repeat(40);
    // (revision, path, the Failed message when the contract names one)
    let rows: [(&str, &str, Option<&str>); 6] = [
        ("", "vendor/nested", Some("not a revision id")),
        ("HEAD", "vendor/nested", Some("not a revision id")),
        ("abcdg", "vendor/nested", Some("not a revision id")),
        ("--all", "vendor/nested", Some("not a revision id")),
        ("HEAD", "", Some("not a revision id")),
        (&id, "", None),
    ];
    for (revision, path, message) in rows {
        let reply = GitVcs::default().record_nested_repository(
            Path::new("/nonexistent-vcs-record-nested"),
            path,
            &Revision(revision.into()),
        );
        match (reply, message) {
            (Err(VcsError::Failed(got)), Some(want)) => assert_eq!(got, want.into(), "{revision:?} {path:?}"),
            (Err(VcsError::Failed(_)), None) => {}
            (other, _) => panic!("{revision:?} {path:?}: {other:?}"),
        }
    }
}

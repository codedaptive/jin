use crate::{GitVcs, Revision, Vcs, VcsError};
use std::path::Path;

type Row<'a> = (&'a str, &'a str, Result<Option<Vec<u8>>, VcsError>);

#[test]
fn file_bytes_at_revision_refuses_before_git_runs() {
    let absent = Path::new("/nonexistent-vcs-file-bytes-at-revision");
    let not_an_id = || Err(VcsError::Failed("not a revision id".into()));
    let rows: [Row; 6] = [
        ("", "file.txt", not_an_id()),
        ("abc", "file.txt", not_an_id()),
        ("HEAD", "file.txt", not_an_id()),
        ("--all", "file.txt", not_an_id()),
        ("HEAD", "-file.txt", not_an_id()),
        ("abcd", "-file.txt", Ok(None)),
    ];
    for (revision, path, expected) in rows {
        assert_eq!(
            GitVcs::default().file_bytes_at_revision(absent, &Revision(revision.into()), path),
            expected,
            "{revision} {path}"
        );
    }
}

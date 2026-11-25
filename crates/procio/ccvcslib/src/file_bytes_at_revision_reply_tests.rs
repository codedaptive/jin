use crate::file_bytes_at_revision_reply::file_bytes_at_revision_reply;
use crate::git_reply::GitReply;
use crate::{VcsError, VcsFailure};

type Row = (GitReply, Result<Option<Vec<u8>>, VcsError>);

fn exit(status: Option<i32>, stderr: &str) -> GitReply {
    GitReply::Exit { status, stderr: stderr.into() }
}

#[test]
fn file_bytes_at_revision_reply_reads_each_reply() {
    let rows: [Row; 10] = [
        (GitReply::Ok(b"bin\xffary\0\nlast line".to_vec()), Ok(Some(b"bin\xffary\0\nlast line".to_vec()))),
        (GitReply::Ok(b"x\n".to_vec()), Ok(Some(b"x\n".to_vec()))),
        (GitReply::Ok(vec![]), Ok(Some(vec![]))),
        (exit(Some(128), "fatal: path 'absent.txt' does not exist in 'abcd'\n"), Ok(None)),
        (exit(Some(128), "fatal: path 'new.txt' exists on disk, but not in 'abcd'\n"), Ok(None)),
        (exit(Some(128), "fatal: path 'sub/sub/a.txt' exists, but not 'sub/a.txt'\n"), Ok(None)),
        (
            exit(Some(1), "path 'x' does not exist in 'abcd'"),
            Err(VcsError::Failed(VcsFailure { message: "path 'x' does not exist in 'abcd'".into(), exit_status: Some(1) })),
        ),
        (
            exit(Some(128), "fatal: invalid object name 'deadbeef'.\n"),
            Err(VcsError::Failed(VcsFailure { message: "fatal: invalid object name 'deadbeef'.".into(), exit_status: Some(128) })),
        ),
        (exit(Some(128), "fatal: not a git repository\n"), Err(VcsError::NotAWorkingCopy)),
        (GitReply::Unavailable, Err(VcsError::Unavailable)),
    ];
    for (reply, expected) in rows {
        let shown = format!("{reply:?}");
        assert_eq!(file_bytes_at_revision_reply(reply), expected, "{shown}");
    }
}

use crate::git_reply::GitReply;
use crate::reply_utf8_line::reply_utf8_line;
use crate::{VcsError, VcsFailure};

#[test]
fn an_answer_that_is_not_utf8_is_a_failure() {
    assert_eq!(
        reply_utf8_line(GitReply::Ok(b"/r/x\xff\n".to_vec())),
        Err(VcsError::Failed("answer is not UTF-8".into()))
    );
}

#[test]
fn only_one_trailing_line_feed_is_stripped() {
    let rows: [(&str, &[u8], Result<String, VcsError>); 6] = [
        ("one LF", b"/r/wt\n", Ok("/r/wt".to_string())),
        ("spaces kept", b"  /r/wt \n", Ok("  /r/wt ".to_string())),
        ("only one LF", b"/r/wt\n\n", Ok("/r/wt\n".to_string())),
        ("no LF", b"/r/wt", Ok("/r/wt".to_string())),
        ("LF alone", b"\n", Err(VcsError::Failed("empty answer".into()))),
        ("a space is an answer", b" \n", Ok(" ".to_string())),
    ];
    for (name, stdout, expected) in rows {
        assert_eq!(reply_utf8_line(GitReply::Ok(stdout.to_vec())), expected, "{name}");
    }
}

#[test]
fn outside_a_repository_is_not_a_working_copy() {
    assert_eq!(
        reply_utf8_line(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: not a git repository (or any of the parent directories): .git\n".to_string(),
        }),
        Err(VcsError::NotAWorkingCopy)
    );
}

#[test]
fn another_exit_is_failed_with_stderr_trimmed() {
    assert_eq!(
        reply_utf8_line(GitReply::Exit { status: Some(1), stderr: "boom\n".to_string() }),
        Err(VcsError::Failed(VcsFailure { message: "boom".into(), exit_status: Some(1) }))
    );
}

#[test]
fn an_unavailable_git_stays_unavailable() {
    assert_eq!(reply_utf8_line(GitReply::Unavailable), Err(VcsError::Unavailable));
}

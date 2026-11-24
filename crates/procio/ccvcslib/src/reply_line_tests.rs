use crate::git_reply::GitReply;
use crate::reply_line::reply_line;
use crate::VcsError;

#[test]
fn a_one_line_answer_is_trimmed() {
    assert_eq!(reply_line(GitReply::Ok(b"  /repo/.git \n".to_vec())), Ok("/repo/.git".to_string()));
}

#[test]
fn a_blank_answer_is_an_empty_answer_failure() {
    for bytes in [&b""[..], b"\n", b" \t\n"] {
        assert_eq!(reply_line(GitReply::Ok(bytes.to_vec())), Err(VcsError::Failed("empty answer".into())));
    }
}

#[test]
fn a_failed_reply_keeps_its_error() {
    assert_eq!(reply_line(GitReply::Unavailable), Err(VcsError::Unavailable));
    assert_eq!(
        reply_line(GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into() }),
        Err(VcsError::NotAWorkingCopy)
    );
}

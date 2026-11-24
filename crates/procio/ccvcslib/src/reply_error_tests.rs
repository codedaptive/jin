use crate::git_reply::GitReply;
use crate::reply_error::reply_error;
use crate::VcsError;

#[test]
fn unit_a_status_128_not_a_repository_is_case_insensitive() {
    assert_eq!(reply_error(GitReply::Exit { status: Some(128), stderr: "fatal: NOT A GIT REPOSITORY\n".into() }), VcsError::NotAWorkingCopy);
}

#[test]
fn unit_a_other_exits_are_trimmed_failures() {
    for status in [Some(1), None] {
        assert_eq!(reply_error(GitReply::Exit { status, stderr: "  not a git repository \n".into() }), VcsError::Failed("not a git repository".into()));
    }
    assert_eq!(reply_error(GitReply::Exit { status: Some(128), stderr: "  fatal: bad object \n".into() }), VcsError::Failed("fatal: bad object".into()));
}

#[test]
fn unit_a_unavailable_is_preserved() {
    assert_eq!(reply_error(GitReply::Unavailable), VcsError::Unavailable);
}

#[test]
fn unit_a_success_used_as_error_means_empty_answer() {
    assert_eq!(reply_error(GitReply::Ok(vec![])), VcsError::Failed("empty answer".into()));
}

use crate::git_reply::GitReply;
use crate::reply_error::reply_error;
use crate::{VcsError, VcsFailure};

#[test]
fn unit_a_status_128_not_a_repository_is_case_insensitive() {
    assert_eq!(reply_error(GitReply::Exit { status: Some(128), stderr: "fatal: NOT A GIT REPOSITORY\n".into() }), VcsError::NotAWorkingCopy);
}

#[test]
fn unit_a_other_exits_are_trimmed_failures_carrying_the_status() {
    let rows = [
        (Some(1), "  not a git repository \n", VcsError::Failed(VcsFailure { message: "not a git repository".into(), exit_status: Some(1) })),
        (None, "  not a git repository \n", VcsError::Failed(VcsFailure { message: "not a git repository".into(), exit_status: None })),
        (Some(128), "  fatal: bad object \n", VcsError::Failed(VcsFailure { message: "fatal: bad object".into(), exit_status: Some(128) })),
    ];
    for (status, stderr, expected) in rows {
        assert_eq!(reply_error(GitReply::Exit { status, stderr: stderr.into() }), expected, "{status:?} {stderr:?}");
    }
}

#[test]
fn unit_a_unavailable_is_preserved() {
    assert_eq!(reply_error(GitReply::Unavailable), VcsError::Unavailable);
}

#[test]
fn unit_a_success_used_as_error_means_empty_answer() {
    assert_eq!(reply_error(GitReply::Ok(vec![])), VcsError::Failed("empty answer".into()));
}

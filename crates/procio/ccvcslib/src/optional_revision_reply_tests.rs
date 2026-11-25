use crate::git_reply::GitReply;
use crate::optional_revision_reply::optional_revision_reply;
use crate::{Revision, VcsError, VcsFailure};

#[test]
fn unit_a_success_trims_revision() {
    assert_eq!(
        optional_revision_reply(GitReply::Ok(b"  abc123\n".to_vec())),
        Ok(Some(Revision("abc123".into())))
    );
}

#[test]
fn unit_a_blank_success_is_an_empty_answer_error() {
    for stdout in ["", " \t\n"] {
        assert_eq!(
            optional_revision_reply(GitReply::Ok(stdout.as_bytes().to_vec())),
            Err(VcsError::Failed("empty answer".into()))
        );
    }
}

#[test]
fn unit_a_exit_one_means_no_revision() {
    assert_eq!(
        optional_revision_reply(GitReply::Exit { status: Some(1), stderr: "missing".into() }),
        Ok(None)
    );
}

#[test]
fn unit_a_exit_128_not_a_repository_is_not_a_working_copy() {
    assert_eq!(
        optional_revision_reply(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: not a git repository (or any parent)\n".into(),
        }),
        Err(VcsError::NotAWorkingCopy)
    );
}

#[test]
fn unit_a_other_exits_fail_with_trimmed_stderr() {
    for status in [Some(2), Some(128), None] {
        assert_eq!(
            optional_revision_reply(GitReply::Exit { status, stderr: "  bad revision\n".into() }),
            Err(VcsError::Failed(VcsFailure { message: "bad revision".into(), exit_status: status })),
            "{status:?}"
        );
    }
    assert_eq!(
        optional_revision_reply(GitReply::Exit { status: Some(2), stderr: "not a git repository".into() }),
        Err(VcsError::Failed(VcsFailure { message: "not a git repository".into(), exit_status: Some(2) }))
    );
}

#[test]
fn unit_a_unavailable_stays_unavailable() {
    assert_eq!(optional_revision_reply(GitReply::Unavailable), Err(VcsError::Unavailable));
}

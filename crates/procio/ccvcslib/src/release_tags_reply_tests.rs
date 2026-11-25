use crate::git_reply::GitReply;
use crate::release_tags_reply::release_tags_reply;
use crate::{VcsError, VcsFailure};

#[test]
fn successful_output_is_trimmed_without_losing_inner_lines() {
    assert_eq!(
        release_tags_reply(GitReply::Ok(b"abc\trefs/tags/v1.0.0\n".to_vec())),
        Ok("abc\trefs/tags/v1.0.0".into())
    );
    assert_eq!(
        release_tags_reply(GitReply::Ok(b" \nfirst\n second\n \t".to_vec())),
        Ok("first\n second".into())
    );
    assert_eq!(release_tags_reply(GitReply::Ok(b" \n".to_vec())), Ok("".into()));
}

#[test]
fn successful_output_decodes_invalid_utf8_lossily() {
    assert_eq!(release_tags_reply(GitReply::Ok(b" a\xff\n".to_vec())), Ok("a\u{fffd}".into()));
}

#[test]
fn unavailable_reply_is_unavailable() {
    assert_eq!(release_tags_reply(GitReply::Unavailable), Err(VcsError::Unavailable));
}

#[test]
fn exit_reports_status_and_only_first_stderr_line() {
    assert_eq!(
        release_tags_reply(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: 'origin' does not appear to be a git repository\nfatal: Could not read\n".into(),
        }),
        Err(VcsError::Failed(VcsFailure { message: "128: fatal: 'origin' does not appear to be a git repository".into(), exit_status: Some(128) }))
    );
    assert_eq!(
        release_tags_reply(GitReply::Exit { status: Some(2), stderr: "".into() }),
        Err(VcsError::Failed(VcsFailure { message: "2: ".into(), exit_status: Some(2) }))
    );
}

#[test]
fn signal_exit_uses_signal_as_status() {
    assert_eq!(
        release_tags_reply(GitReply::Exit { status: None, stderr: "killed\n".into() }),
        Err(VcsError::Failed("signal: killed".into()))
    );
}

#[test]
fn not_a_git_repository_is_still_a_failed_remote_query() {
    assert_eq!(
        release_tags_reply(GitReply::Exit {
            status: Some(128),
            stderr: "fatal: not a git repository (or any parent)\n".into(),
        }),
        Err(VcsError::Failed(VcsFailure { message: "128: fatal: not a git repository (or any parent)".into(), exit_status: Some(128) }))
    );
}

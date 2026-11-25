use crate::git_reply::GitReply;
use crate::rule_files_reply::rule_files_reply;
use crate::{VcsError, VcsFailure};
use std::path::{Path, PathBuf};

#[test]
fn blank_output_has_no_rule_files() {
    for bytes in [&b""[..], b" \t\n"] {
        assert_eq!(rule_files_reply(GitReply::Ok(bytes.to_vec()), None), Ok(vec![]));
    }
}

#[test]
fn home_expands_only_tilde_and_tilde_slash() {
    let home = Some(Path::new("/home/test"));
    assert_eq!(rule_files_reply(GitReply::Ok(b"~".to_vec()), home), Ok(vec![PathBuf::from("/home/test")]));
    assert_eq!(
        rule_files_reply(GitReply::Ok(b"~/x/ignore".to_vec()), home),
        Ok(vec![PathBuf::from("/home/test/x/ignore")])
    );
    assert_eq!(
        rule_files_reply(GitReply::Ok(b"~other/x".to_vec()), home),
        Ok(vec![PathBuf::from("~other/x")])
    );
}

#[test]
fn tilde_stays_literal_without_home() {
    assert_eq!(rule_files_reply(GitReply::Ok(b"~".to_vec()), None), Ok(vec![PathBuf::from("~")]));
    assert_eq!(rule_files_reply(GitReply::Ok(b"~/x".to_vec()), None), Ok(vec![PathBuf::from("~/x")]));
}

#[test]
fn absolute_and_relative_paths_are_trimmed_but_not_joined() {
    let home = Some(Path::new("/home/test"));
    assert_eq!(
        rule_files_reply(GitReply::Ok(b"/abs/ignore\n".to_vec()), home),
        Ok(vec![PathBuf::from("/abs/ignore")])
    );
    assert_eq!(rule_files_reply(GitReply::Ok(b"rel/ignore".to_vec()), home), Ok(vec![PathBuf::from("rel/ignore")]));
}

#[test]
fn invalid_utf8_is_decoded_lossily() {
    assert_eq!(rule_files_reply(GitReply::Ok(b" x\xff\n".to_vec()), None), Ok(vec![PathBuf::from("x\u{fffd}")]));
}

#[test]
fn unset_key_has_no_rule_files() {
    assert_eq!(rule_files_reply(GitReply::Exit { status: Some(1), stderr: "missing".into() }, None), Ok(vec![]));
}

#[test]
fn failed_and_unavailable_replies_keep_their_errors() {
    assert_eq!(
        rule_files_reply(GitReply::Exit { status: Some(128), stderr: "fatal: not a git repository".into() }, None),
        Err(VcsError::NotAWorkingCopy)
    );
    assert_eq!(
        rule_files_reply(GitReply::Exit { status: Some(2), stderr: "boom\n".into() }, None),
        Err(VcsError::Failed(VcsFailure { message: "boom".into(), exit_status: Some(2) }))
    );
    assert_eq!(rule_files_reply(GitReply::Unavailable, None), Err(VcsError::Unavailable));
}

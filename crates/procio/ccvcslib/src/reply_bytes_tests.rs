//! Expected values are the contract of `reply_bytes`: Ok's bytes untouched, any other reply as `reply_error` reads it.

use crate::git_reply::GitReply;
use crate::reply_bytes::reply_bytes;
use crate::{VcsError, VcsFailure};

#[test]
fn a_success_is_its_bytes_untouched() {
    assert_eq!(reply_bytes(GitReply::Ok(vec![b' ', b'a', 0xff, 0, b'\n'])), Ok(vec![b' ', b'a', 0xff, 0, b'\n']));
}

#[test]
fn failures_use_error_mapping() {
    assert_eq!(reply_bytes(GitReply::Unavailable), Err(VcsError::Unavailable));
    assert_eq!(
        reply_bytes(GitReply::Exit { status: Some(128), stderr: "Not a git repository".into() }),
        Err(VcsError::NotAWorkingCopy)
    );
    assert_eq!(
        reply_bytes(GitReply::Exit { status: Some(2), stderr: " bad \n".into() }),
        Err(VcsError::Failed(VcsFailure { message: "bad".into(), exit_status: Some(2) }))
    );
}

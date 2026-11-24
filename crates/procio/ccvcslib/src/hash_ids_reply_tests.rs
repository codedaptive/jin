use crate::hash_ids_reply::hash_ids_reply;
use crate::VcsError;

#[test]
fn zut_hash_ids_reply_accepts_two_lines_with_trailing_newline() {
    assert_eq!(hash_ids_reply("abc\ndef\n", 2), Ok(vec!["abc".into(), "def".into()]));
}

#[test]
fn zut_hash_ids_reply_trims_crlf_lines() {
    assert_eq!(hash_ids_reply(" abc \r\n def \r\n", 2), Ok(vec!["abc".into(), "def".into()]));
}

#[test]
fn zut_hash_ids_reply_rejects_one_fewer_line() {
    assert!(matches!(hash_ids_reply("abc\n", 2), Err(VcsError::Failed(_))));
}

#[test]
fn zut_hash_ids_reply_rejects_one_extra_line() {
    assert!(matches!(hash_ids_reply("abc\ndef\nghi\n", 2), Err(VcsError::Failed(_))));
}

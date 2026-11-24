use crate::file_at_revision_reply::file_at_revision_reply;
use crate::VcsError;

#[test]
fn file_at_revision_reply_preserves_text_and_whitespace() {
    assert_eq!(file_at_revision_reply(b"  first\nsecond\n".to_vec()), Ok("  first\nsecond\n".into()));
    assert_eq!(file_at_revision_reply(vec![]), Ok(String::new()));
}

#[test]
fn file_at_revision_reply_decodes_invalid_utf8_lossily() {
    assert_eq!(file_at_revision_reply(vec![0xff, 0xfe, b'b', b'\n']), Ok("\u{fffd}\u{fffd}b\n".into()));
}

#[test]
fn file_at_revision_reply_rejects_output_over_64_mib() {
    assert!(matches!(file_at_revision_reply(vec![b'x'; 64 * 1024 * 1024 + 1]), Err(VcsError::Failed(_))));
}

#[test]
fn file_at_revision_reply_keeps_output_of_exactly_64_mib() {
    let answer = file_at_revision_reply(vec![b'x'; 64 * 1024 * 1024]).unwrap();
    assert_eq!(answer.len(), 67_108_864);
}

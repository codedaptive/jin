use std::io;

use super::PublishError;

#[test]
fn a_list_mismatch_names_both_hashes() {
    let error = PublishError::ListMismatch { expected: "aaaa".into(), got: "bbbb".into() };
    assert_eq!(error.to_string(), "the receipt names the test list aaaa, but the names given hash to bbbb");
}

#[test]
fn an_io_error_keeps_its_message() {
    let error = PublishError::from(io::Error::other("disk full"));
    assert_eq!(error, PublishError::Io("disk full".into()));
    assert_eq!(error.to_string(), "cannot write the receipt: disk full");
}

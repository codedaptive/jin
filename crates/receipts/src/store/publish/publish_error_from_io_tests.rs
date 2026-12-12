use std::io;

use super::PublishError;

#[test]
fn an_io_error_keeps_its_message() {
    let error = PublishError::from(io::Error::other("disk full"));
    assert_eq!(error, PublishError::Io("disk full".into()));
    assert_eq!(error.to_string(), "cannot write the receipt: disk full");
}

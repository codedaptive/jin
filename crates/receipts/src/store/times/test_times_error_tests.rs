use std::io;

use super::TestTimesError;

#[test]
fn from_io_keeps_the_error_text() {
    assert_eq!(TestTimesError::from(io::Error::other("full")), TestTimesError::Io("full".into()));
}

#[test]
fn display_names_the_invalid_id() {
    assert!(TestTimesError::NotAReceiptId("../x".into()).to_string().contains("../x"));
}

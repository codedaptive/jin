use std::error::Error;

use super::PublishError;

#[test]
fn publish_errors_have_no_source() {
    for error in [
        PublishError::Io("disk full".into()),
        PublishError::ListMismatch { expected: "abcd".into(), got: "1234".into() },
        PublishError::LogChanged { path: "check.log".into() },
        PublishError::NotSettled,
    ] {
        assert!(error.source().is_none(), "{error:?}");
    }
}

// codechi:test zut
use super::build_message::build_message;
use cjin_runner::ListingError;

#[test]
fn build_errors_keep_their_message() {
    for (error, expected) in [
        (ListingError::Fatal("no target".into()), "no target"),
        (ListingError::Failed { message: "compile error".into(), reads: vec![] }, "compile error"),
        (ListingError::Pending { message: "pending".into(), tracer_fault: false, tests: vec![] }, "pending"),
    ] {
        assert_eq!(build_message(&error), expected, "{error:?}");
    }
}

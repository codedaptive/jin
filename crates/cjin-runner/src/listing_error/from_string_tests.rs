// codechi:test zut
use crate::ListingError;

#[test]
fn only_the_bound_leaves_the_listing_pending() {
    for (text, pending) in [
        ("x was stopped at the bound --within gave this invocation", true),
        ("4:x was stopped at the 5 s deadline, with every process it started.", false),
        ("build failed", false),
        ("1:the Swift build of the tests of app failed: error: x", false),
        ("1:x was stopped at the bound --within gave this invocation", false),
    ] {
        match ListingError::from(text.to_owned()) {
            ListingError::Pending { message, tracer_fault: false, tests } if pending && tests.is_empty() => assert_eq!(message, text),
            ListingError::Fatal(message) if !pending => assert_eq!(message, text),
            other => panic!("{text}: unexpected {other:?}"),
        }
    }
}

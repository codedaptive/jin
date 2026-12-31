// codechi:test zut
use crate::ListingError;

#[test]
fn strings_are_always_fatal() {
    for text in [
        crate::told_to_stop("x").as_str(),
        "x was stopped at the bound --within gave this invocation",
        "4:x was stopped at the 5 s deadline, with every process it started.",
        "build failed",
        "1:the Swift build of the tests of app failed: error: x",
        "1:x was stopped at the bound --within gave this invocation",
        "1:x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
    ] {
        let error = ListingError::from(text.to_owned());
        assert!(matches!(error, ListingError::Fatal(ref message) if message == text), "{error:?}");
    }
}

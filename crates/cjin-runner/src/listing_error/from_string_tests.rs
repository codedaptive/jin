// codechi:test zut
use crate::ListingError;

#[test]
fn the_bound_or_a_stop_leaves_the_listing_pending() {
    let told = crate::told_to_stop("x");
    for (text, pending) in [
        (told.as_str(), true),
        ("x was stopped at the bound --within gave this invocation", true),
        ("4:x was stopped at the 5 s deadline, with every process it started.", false),
        ("build failed", false),
    ] {
        match ListingError::from(text.to_owned()) {
            ListingError::Pending { message, tracer_fault: false, tests } if pending && tests.is_empty() => assert_eq!(message, text),
            ListingError::Fatal(message) if !pending => assert_eq!(message, text),
            other => panic!("{text}: unexpected {other:?}"),
        }
    }
}

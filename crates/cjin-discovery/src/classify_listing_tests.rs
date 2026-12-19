use crate::classify_listing::classify_listing;
use cjin_runner::ListingError;

#[test]
fn build_failure_quoting_a_stop_is_still_fatal() {
    let message = format!("1:{}", cjin_runner::told_to_stop("build"));
    let result = classify_listing(ListingError::Fatal(message.clone()));
    assert!(matches!(result, ListingError::Fatal(error) if error == message));
}

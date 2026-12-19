use cjin_runner::ListingError;

pub(crate) fn classify_listing(error: ListingError) -> ListingError {
    let ListingError::Fatal(message) = error else {
        return error;
    };
    if !cjin_runner::ended_by_stop(&message) && !cjin_runner::at_bound(&message) {
        return ListingError::Fatal(message);
    }
    ListingError::Pending {
        message: message.strip_prefix("4:").unwrap_or(&message).to_owned(),
        tracer_fault: false,
        tests: Vec::new(),
    }
}

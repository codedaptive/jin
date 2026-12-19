use cjin_runner::ListingError;

pub(super) fn build_message(error: &ListingError) -> String {
    match error {
        ListingError::Fatal(message) | ListingError::Failed { message, .. } | ListingError::Pending { message, .. } => message.clone(),
    }
}

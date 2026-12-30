use cjin_runner::{Discovery, ListingError};

pub(super) fn failed_collection(
    message: String, untracked: &[String], unreliable: bool,
    keep: impl FnOnce() -> Result<Discovery, ListingError>,
) -> Result<Discovery, ListingError> {
    if !untracked.is_empty() {
        return Err(ListingError::Fatal(cjin_runner::untracked_detail(&message, untracked, "pytest collection")));
    }
    let discovery = keep()?;
    if unreliable {
        return Err(ListingError::Fatal(message));
    }
    Err(ListingError::Failed { message, reads: discovery.rows })
}

#[cfg(test)]
#[path = "failed_collection_tests.rs"]
mod tests;

use crate::{listing_stop, listing_text, Refused};
use cjin_runner::{Discovery, ListingError};

pub(crate) fn fresh_listing(
    refused: &mut Refused, source: &str, list: impl FnOnce() -> Result<Discovery, ListingError>,
) -> Option<Result<Discovery, ListingError>> {
    let told = cjin_runner::stop_requested();
    if told || past_bound() {
        let stop = if told { cjin_runner::told_to_stop(&format!("{source} listing")) }
            else { cjin_runner::stopped_text("a listing", std::time::Duration::ZERO, true, "") };
        refused.record_stop(source.to_owned(), stop, None);
        return None;
    }
    let listing = list();
    let told = cjin_runner::stop_requested();
    let (error, fault) = match &listing {
        Err(ListingError::Fatal(message)) => (Some(listing_text(message)), None),
        Err(ListingError::Pending { message, fault, .. }) => (Some(listing_text(message)), fault.as_ref()),
        Ok(_) => (None, None),
    };
    if let Some(stop) = listing_stop::listing_stop(source, error, told) {
        refused.record_stop(source.to_owned(), stop, fault.cloned());
        return None;
    }
    Some(listing)
}

fn past_bound() -> bool {
    cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end)
}

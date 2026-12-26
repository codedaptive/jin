use crate::{listing_stop, listing_text, Refused};
use cjin_runner::{Discovery, ListingError, StopKind};

pub(crate) fn fresh_listing(
    refused: &mut Refused, source: &str, list: impl FnOnce() -> Result<Discovery, Box<ListingError>>,
) -> Option<Result<Discovery, Box<ListingError>>> {
    if let Some(kind) = cjin_runner::launch_refused() {
        let stop = if kind == StopKind::Bound {
            cjin_runner::stopped_text("a listing", std::time::Duration::ZERO, true, "")
        } else {
            cjin_runner::refused_by_stop(&format!("{source} listing"))
        };
        refused.record_stop(source.to_owned(), stop, kind, None);
        return None;
    }
    let listing = list();
    let told = cjin_runner::stop_requested();
    let (error, fault) = match listing.as_ref().map_err(|error| &**error) {
        Err(ListingError::Fatal(message)) => (Some((listing_text(message), None)), None),
        Err(ListingError::Pending { message, stop, fault, .. }) => (Some((listing_text(message), *stop)), fault.as_ref()),
        Ok(_) => (None, None),
    };
    if let Some((stop, kind)) = listing_stop::listing_stop(source, error, told) {
        refused.record_stop(source.to_owned(), stop, kind, fault.cloned());
        return None;
    }
    Some(listing)
}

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
        refused.record_stop(source.to_owned(), stop, kind);
        return None;
    }
    let listing = list();
    let (error, fault, tracer_reason) = match listing.as_ref().map_err(|error| &**error) {
        Err(ListingError::Fatal(message) | ListingError::Failed { message, .. }) => (Some((listing_text(message), None)), None, None),
        Err(ListingError::Pending { message, stop, fault, tracer_reason, .. }) => {
            (Some((listing_text(message), *stop)), fault.as_ref(), tracer_reason.as_deref())
        }
        Ok(_) => (None, None, None),
    };
    if let Some((stop, kind)) = listing_stop::listing_stop(error) {
        refused.add_fault(fault.cloned(), tracer_reason);
        if tracer_reason.is_some() {
            refused.tracer_faulted.push(source.to_owned());
        }
        refused.record_stop(source.to_owned(), stop, kind);
        return None;
    }
    Some(listing)
}

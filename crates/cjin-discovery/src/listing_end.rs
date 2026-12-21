use crate::{build_end::build_end, Refused};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub(crate) fn listing_end(
    ends: &mut BTreeMap<String, Instant>,
    listing: &str,
    source: &str,
    build: Duration,
    within: Option<Instant>,
    now: Instant,
    refused: &mut Refused,
) -> Option<Instant> {
    if let Some(end) = ends.get(listing).copied() {
        if now < end {
            return Some(end);
        }
        let message = cjin_runner::stopped_text(&format!("{listing} listing"), build, false, "listing-timeout");
        refused.failed.push(source.to_owned());
        refused.faulted.push((source.to_owned(), message.strip_prefix("4:").unwrap_or(&message).to_owned()));
        return None;
    }
    let end = build_end(now, build, within);
    ends.insert(listing.to_owned(), end);
    Some(end)
}

#[cfg(test)]
#[path = "listing_end_tests.rs"]
mod tests;

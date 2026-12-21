use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub(crate) fn listing_end(
    ends: &mut BTreeMap<String, Instant>,
    listing: &str,
    build: Duration,
    within: Option<Instant>,
    now: Instant,
) -> Result<Instant, String> {
    if let Some(end) = ends.get(listing).copied() {
        if now >= end {
            let message = cjin_runner::stopped_text(&format!("{listing} listing"), build, false, "listing-timeout");
            return Err(message.strip_prefix("4:").unwrap_or(&message).to_owned());
        }
        return Ok(end);
    }
    let end = now + build;
    let end = within.map_or(end, |bound| end.min(bound));
    ends.insert(listing.to_owned(), end);
    Ok(end)
}

#[cfg(test)]
#[path = "listing_end_tests.rs"]
mod tests;

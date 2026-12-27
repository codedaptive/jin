use cjin_runner::{Discovery, ListingError, Uncollected};

pub(crate) fn uncollected_fault(
    root: &str, discovery: Discovery, uncollected: Vec<Uncollected>,
) -> Result<Discovery, ListingError> {
    if uncollected.is_empty() {
        return Ok(discovery);
    }
    let message = uncollected.into_iter().map(|file| {
        format!("Listing {root}: pytest could not collect {}:\n{}", file.path, file.output)
    }).collect::<Vec<_>>().join("\n");
    Err(ListingError::Pending { message, stop: None, tracer_fault: false, tests: discovery.tests, fault: None })
}

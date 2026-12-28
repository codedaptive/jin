use cjin_discovery::Refused;
use std::time::Instant;

pub(super) fn root_moment(refused: &Refused, source: &str) -> Option<Instant> {
    if refused.faulted.iter().any(|(root, _)| root == source) {
        return refused.temp_met;
    }
    let why = refused.listing_why(source);
    refused.met_faults.iter().filter(|m| why.contains(&m.cause)).map(|m| m.met).min()
}

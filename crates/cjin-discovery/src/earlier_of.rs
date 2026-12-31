use std::time::Instant;

pub(crate) fn earlier_of(stop: Option<Instant>, bound: Option<Instant>) -> Option<Instant> {
    stop.into_iter().chain(bound).min()
}

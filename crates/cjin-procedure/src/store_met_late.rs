use std::time::{Duration, Instant};

pub(crate) fn store_met_late(latched: Duration, now: Duration, at: Instant, end: Option<Instant>) -> Option<Instant> {
    let met = at.checked_sub(now.saturating_sub(latched)).unwrap_or(at);
    end.is_some_and(|end| met >= end).then_some(met)
}

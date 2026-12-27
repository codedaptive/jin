use crate::stop_cause::StopCause;
use std::time::Instant;

pub fn first_reached(
    own_end: Option<Instant>, bound: Option<Instant>, stop_at: Option<Instant>, seen: Instant,
) -> (Option<StopCause>, bool) {
    if stop_at.is_some_and(|at| {
        at <= seen
            && own_end.is_none_or(|end| crate::stop_by::stop_by(at, end))
            && bound.is_none_or(|end| crate::stop_before::stop_before(at, end))
    }) {
        return (None, true);
    }
    let first = own_end.into_iter().map(|end| (end, StopCause::OverLimit))
        .chain(bound.map(|end| (end, StopCause::Bound)))
        .filter(|(end, _)| *end <= seen)
        .min_by_key(|(end, _)| *end);
    (first.map(|(_, cause)| cause), false)
}

#[cfg(test)]
#[path = "first_reached_tests.rs"]
mod tests;

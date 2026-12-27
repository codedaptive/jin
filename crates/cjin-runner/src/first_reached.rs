use procio::StopCause;
use std::time::Instant;

pub(crate) fn first_reached(
    own_end: Option<Instant>, bound: Option<Instant>, stop_at: Option<Instant>, seen: Instant,
) -> (Option<StopCause>, bool) {
    let first = own_end.into_iter().map(|end| (end, StopCause::OverLimit))
        .chain(bound.map(|end| (end, StopCause::Bound)))
        .filter(|(end, _)| *end <= seen)
        .min_by_key(|(end, _)| *end);
    let requested = stop_at.is_some_and(|at| at <= seen && first.is_none_or(|(when, _)| at < when));
    (if requested { None } else { first.map(|(_, cause)| cause) }, requested)
}

#[cfg(test)]
#[path = "first_reached_tests.rs"]
mod tests;

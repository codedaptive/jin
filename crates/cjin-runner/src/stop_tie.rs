use std::time::Instant;

pub(crate) fn stop_tie(by_bound: bool) -> fn(Instant, Instant) -> bool {
    if by_bound { procio::stop_before } else { procio::stop_by }
}

#[cfg(test)]
#[path = "stop_tie_tests.rs"]
mod tests;

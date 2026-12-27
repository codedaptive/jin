use std::time::Instant;

pub(crate) fn ended_after_stop(seen: Option<Instant>, requested_at: Option<Instant>) -> bool {
    requested_at.is_some_and(|at| seen.is_none_or(|seen| seen >= at))
}

#[cfg(test)]
#[path = "ended_after_stop_tests.rs"]
mod tests;

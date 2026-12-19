use std::time::{Duration, Instant};

pub(crate) fn git_until(now: Instant, limit: Duration, bound: Option<Instant>) -> (Instant, bool) {
    let end = now + limit;
    match bound {
        Some(until) if until < end => (until, true),
        _ => (end, false),
    }
}

#[cfg(test)]
#[path = "git_until_tests.rs"]
mod tests;

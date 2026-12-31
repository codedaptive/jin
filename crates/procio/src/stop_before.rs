use std::time::Instant;

pub fn stop_before(at: Instant, end: Instant) -> bool {
    at < end
}

#[cfg(test)]
#[path = "stop_before_tests.rs"]
mod tests;

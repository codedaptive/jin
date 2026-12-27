use std::time::Instant;

pub fn stop_by(at: Instant, end: Instant) -> bool {
    at <= end
}

#[cfg(test)]
#[path = "stop_by_tests.rs"]
mod tests;

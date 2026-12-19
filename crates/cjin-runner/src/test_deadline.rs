use std::time::Duration;

pub fn test_deadline() -> Duration {
    crate::set_limits::in_force().0
}

#[cfg(test)]
#[path = "test_deadline_tests.rs"]
mod tests;

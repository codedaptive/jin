use std::time::Duration;

pub fn build_deadline() -> Duration {
    crate::in_force::in_force().1
}

#[cfg(test)]
#[path = "build_deadline_tests.rs"]
mod tests;

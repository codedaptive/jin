//! The limits of one invocation (spec section 9).

use std::time::Duration;

/// At most this many tests run in one invocation.
pub const MAX_TESTS: usize = 60;
/// At most this much estimated test time runs in one invocation.
pub const MAX_ESTIMATE_MS: i64 = 5 * 60 * 1000;
/// No test starts once this wall time has passed less its deadline.
pub const WALL: Duration = Duration::from_secs(6 * 60);

/// How many of the planned tests fit one invocation, by count and estimate, in order.
pub fn fitting(estimates: &[i64]) -> usize {
    let mut total = 0;
    for (n, ms) in estimates.iter().enumerate() {
        total += ms;
        if n >= MAX_TESTS || total > MAX_ESTIMATE_MS {
            return n;
        }
    }
    estimates.len()
}

/// Each test's deadline (spec section 9).
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

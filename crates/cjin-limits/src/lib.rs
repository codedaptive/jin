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
    fitting_wide(estimates, 1)
}

/// How many fit one recording invocation that runs `width` tests at once: each worker gets the bounds one serial
/// invocation has, so the wall time of the invocation stays that of a serial one.
pub fn fitting_wide(estimates: &[i64], width: usize) -> usize {
    let width = width.max(1);
    let mut total = 0;
    for (n, ms) in estimates.iter().enumerate() {
        total += ms;
        if n >= MAX_TESTS * width || total > MAX_ESTIMATE_MS * width as i64 {
            return n;
        }
    }
    estimates.len()
}

/// Each test's deadline (spec section 9).
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// Estimated minutes and number of invocations for the same selection in both report formats.
pub fn batch_totals(estimates: &[i64]) -> (f64, usize) {
    let minutes = estimates.iter().sum::<i64>() as f64 / 60000.0;
    let mut rest = estimates;
    let mut batches = 0;
    while !rest.is_empty() {
        rest = &rest[fitting(rest).max(1)..];
        batches += 1;
    }
    (minutes, batches)
}

/// Summarizes the current selection, including the final partial batch after a fresh diff.
pub fn batch_message(estimates: &[i64], changed: &str) -> Option<String> {
    let count = estimates.len();
    let (minutes, batches) = batch_totals(estimates);
    (count > 0).then(|| format!(
        "This change needs {count} tests, about {minutes:.1} min, in {batches} batches of at most {MAX_TESTS} tests and {} min: {changed}.",
        MAX_ESTIMATE_MS / 60000
    ))
}

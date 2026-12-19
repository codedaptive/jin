use std::time::Duration;

#[cfg(test)]
#[path = "slow_line_tests.rs"]
mod tests;

pub(crate) fn slow_line(file: &str, elapsed: Duration) -> String {
    format!("ccjin: {file} still running after {} s", elapsed.as_secs())
}

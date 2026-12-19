use std::time::Duration;

pub(crate) fn longer_minutes(limit: Duration) -> u128 {
    limit.as_nanos().div_ceil(Duration::from_secs(30).as_nanos()).max(1)
}

#[cfg(test)]
#[path = "longer_minutes_tests.rs"]
mod tests;

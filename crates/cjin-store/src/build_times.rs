use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 86_400;

pub fn build_times(now: SystemTime) -> (String, String) {
    let seconds = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    (utc(seconds), utc(seconds.saturating_sub(7 * SECONDS_PER_DAY)))
}

fn utc(seconds: u64) -> String {
    let days_since_march_zero = seconds / SECONDS_PER_DAY + 719_468;
    let era = days_since_march_zero / 146_097;
    let days = days_since_march_zero % 146_097;
    let years = (days - days / 1_460 + days / 36_524 - days / 146_096) / 365;
    let day_of_year = days - (365 * years + years / 4 - years / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = (march_month + 2) % 12 + 1;
    let year = era * 400 + years + u64::from(month <= 2);
    let hour = seconds / 3600 % 24;
    let minute = seconds / 60 % 60;
    let second = seconds % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
#[path = "build_times_tests.rs"]
mod tests;

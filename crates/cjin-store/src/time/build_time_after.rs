use crate::time::utc::utc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn build_time_after(stored: Option<&str>, now: SystemTime) -> String {
    let now = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    utc(stored.and_then(seconds_of).map_or(now, |last| now.max(last + 1)))
}

fn seconds_of(stamp: &str) -> Option<u64> {
    let field = |from: usize, to: usize| stamp.get(from..to)?.parse::<u64>().ok();
    let (month, day) = (field(5, 7)?, field(8, 10)?);
    let march_year = field(0, 4)?.checked_sub(u64::from(month <= 2))?;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day.checked_sub(1)?;
    let years = march_year % 400;
    let days = (march_year / 400 * 146_097 + years * 365 + years / 4 - years / 100 + day_of_year).checked_sub(719_468)?;
    let seconds = days * 86_400 + field(11, 13)? * 3600 + field(14, 16)? * 60 + field(17, 19)?;
    (utc(seconds) == stamp).then_some(seconds)
}

#[cfg(test)]
#[path = "build_time_after_tests.rs"]
mod tests;

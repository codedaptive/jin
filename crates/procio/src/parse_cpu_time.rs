//! `parse_cpu_time`: the `time` column of `ps`, as a duration.

use std::time::Duration;

/// Reads `[[D-]H:]M:S[.frac]`. macOS prints `115:47.33` (minutes past 59, no hours) and `0:00.03`; Linux procps
/// prints `00:01:02` and `1-02:03:04`. Anything else is `None`.
pub(crate) fn parse_cpu_time(s: &str) -> Option<Duration> {
    let (days, clock) = match s.split_once('-') {
        Some((days, clock)) => (Some(digits(days)?), clock),
        None => (None, s),
    };
    let parts: Vec<&str> = clock.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [m, s] if days.is_none() => (0, digits(m)?, *s),
        [h, m, s] => (digits(h)?, digits(m)?, *s),
        _ => return None,
    };
    let (whole, nanos) = match seconds.split_once('.') {
        Some((whole, frac)) => (digits(whole)?, fraction_nanos(frac)?),
        None => (digits(seconds)?, 0),
    };
    let total = ((days.unwrap_or(0) * 24 + hours) * 60 + minutes) * 60 + whole;
    Some(Duration::new(total, nanos))
}

/// A non-empty run of ASCII digits as a number; `u64::from_str` alone would also take a leading `+`.
fn digits(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// The digits after the decimal point as nanoseconds; digits past the ninth are below a nanosecond and dropped.
fn fraction_nanos(frac: &str) -> Option<u32> {
    if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let padded = format!("{:0<9}", &frac[..frac.len().min(9)]);
    padded.parse().ok()
}

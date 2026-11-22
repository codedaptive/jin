//! age_text: a receipt's age as a person reads it.

/// `seconds` in the largest whole unit it reaches, rounded down: `{n} s` under a minute, `{n} min` under an hour,
/// `{n} h` under a day, else `{n} d`.
pub fn age_text(seconds: u64) -> String {
    match seconds {
        0..=59 => format!("{seconds} s"),
        60..=3599 => format!("{} min", seconds / 60),
        3600..=86399 => format!("{} h", seconds / 3600),
        _ => format!("{} d", seconds / 86400),
    }
}

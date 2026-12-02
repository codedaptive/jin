use super::utc_rfc3339;

/// The unix seconds of a `YYYY-MM-DDTHH:MM:SSZ` timestamp, the inverse of `utc_rfc3339`; None for anything else.
/// The fields are read where that shape puts them, then the seconds are written back with `utc_rfc3339`: a field out
/// of range (month 13, hour 24, February 30) does not come back as the same text, so it is refused without a range
/// check per field.
pub fn unix_from_rfc3339(text: &str) -> Option<u64> {
    let field = |at: usize, len: usize| -> Option<i64> {
        let digits = text.get(at..at + len)?;
        digits.bytes().all(|b| b.is_ascii_digit()).then(|| digits.parse().ok())?
    };
    let days = days_from_civil(field(0, 4)?, field(5, 2)?, field(8, 2)?);
    let seconds = days * 86_400 + field(11, 2)? * 3_600 + field(14, 2)? * 60 + field(17, 2)?;
    let unix = u64::try_from(seconds).ok()?;
    (utc_rfc3339(unix) == text).then_some(unix)
}

/// Days since 1970-01-01 of a civil date, by Howard Hinnant's days-from-civil, the inverse of `utc_rfc3339`'s
/// civil-from-days: years start on 1 March, so the leap day falls last and needs no special case. Negative before
/// 1970.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

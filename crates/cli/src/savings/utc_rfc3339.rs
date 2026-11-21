/// `unix_secs` as a UTC timestamp, `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_rfc3339(unix_secs: u64) -> String {
    let secs = unix_secs % 86_400;
    let (year, month, day) = civil_from_days(unix_secs / 86_400);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", secs / 3_600, secs / 60 % 60, secs % 60)
}

/// Year, month and day of `days` since 1970-01-01, by Howard Hinnant's civil-from-days: count in 400-year eras of
/// 146,097 days from 0000-03-01, so the leap day falls last in each year and needs no special case.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (era * 400 + yoe + u64::from(month <= 2), month, day)
}

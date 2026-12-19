pub(crate) fn utc_text(unix_secs: u64) -> String {
    let days = unix_secs / 86400 + 719468;
    let era = days / 146097;
    let day = days % 146097;
    let y = (day - day / 1460 + day / 36524 - day / 146096) / 365;
    let ordinal = day - (365 * y + y / 4 - y / 100);
    let march_month = (5 * ordinal + 2) / 153;
    let date = ordinal - (153 * march_month + 2) / 5 + 1;
    let month = (march_month + 2) % 12 + 1;
    let year = era * 400 + y + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{date:02}T{:02}:{:02}:{:02}Z", unix_secs / 3600 % 24, unix_secs / 60 % 60, unix_secs % 60)
}

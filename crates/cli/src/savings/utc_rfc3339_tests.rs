use super::utc_rfc3339;

#[test]
fn the_epoch() {
    assert_eq!(utc_rfc3339(0), "1970-01-01T00:00:00Z");
}

#[test]
fn the_last_second_of_the_first_day() {
    assert_eq!(utc_rfc3339(86_399), "1970-01-01T23:59:59Z");
}

#[test]
fn the_second_day() {
    assert_eq!(utc_rfc3339(86_400), "1970-01-02T00:00:00Z");
}

#[test]
fn a_leap_day_in_a_400_year_leap_year() {
    assert_eq!(utc_rfc3339(951_782_400), "2000-02-29T00:00:00Z");
}

#[test]
fn new_year_2026() {
    assert_eq!(utc_rfc3339(1_767_225_600), "2026-01-01T00:00:00Z");
}

#[test]
fn hours_minutes_and_seconds() {
    // 2026-01-01 plus 13 h 5 min 9 s.
    assert_eq!(utc_rfc3339(1_767_225_600 + 13 * 3_600 + 5 * 60 + 9), "2026-01-01T13:05:09Z");
}

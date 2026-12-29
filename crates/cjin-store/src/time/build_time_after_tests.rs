// codechi:test zut
use crate::build_time_after;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn the_later_of_now_and_one_second_after_the_stored_stamp() {
    let new_year = UNIX_EPOCH + Duration::from_secs(1_735_689_600);
    for (name, stored, now, expected) in [
        ("none", None, new_year, "2025-01-01T00:00:00Z"),
        ("earlier", Some("2024-12-31T23:59:58Z"), new_year, "2025-01-01T00:00:00Z"),
        ("one second earlier", Some("2024-12-31T23:59:59Z"), new_year, "2025-01-01T00:00:00Z"),
        ("equal", Some("2025-01-01T00:00:00Z"), new_year, "2025-01-01T00:00:01Z"),
        ("same second", Some("2025-01-01T00:00:00Z"), new_year + Duration::from_millis(900), "2025-01-01T00:00:01Z"),
        ("later", Some("2025-06-15T12:30:30Z"), new_year, "2025-06-15T12:30:31Z"),
        ("minute", Some("2025-06-15T12:30:59Z"), new_year, "2025-06-15T12:31:00Z"),
        ("day", Some("2025-06-15T23:59:59Z"), new_year, "2025-06-16T00:00:00Z"),
        ("year", Some("1999-12-31T23:59:59Z"), UNIX_EPOCH, "2000-01-01T00:00:00Z"),
        ("into a leap day", Some("2024-02-28T23:59:59Z"), UNIX_EPOCH, "2024-02-29T00:00:00Z"),
        ("out of a leap day", Some("2024-02-29T23:59:59Z"), UNIX_EPOCH, "2024-03-01T00:00:00Z"),
        ("no leap day", Some("2025-02-28T23:59:59Z"), UNIX_EPOCH, "2025-03-01T00:00:00Z"),
        ("not a stamp", Some("x"), new_year, "2025-01-01T00:00:00Z"),
        ("empty", Some(""), new_year, "2025-01-01T00:00:00Z"),
        ("a space for the T", Some("2030-01-01 00:00:00Z"), new_year, "2025-01-01T00:00:00Z"),
        ("no such day", Some("2030-02-30T00:00:00Z"), new_year, "2025-01-01T00:00:00Z"),
        ("zero fields", Some("0000-00-00T00:00:00Z"), new_year, "2025-01-01T00:00:00Z"),
    ] {
        assert_eq!(build_time_after(stored, now), expected, "{name}");
    }
}

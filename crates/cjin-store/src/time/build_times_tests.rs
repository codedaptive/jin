// codechi:test zut
use crate::build_times;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn utc_now_and_seven_day_cutoff() {
    let new_year = UNIX_EPOCH + Duration::from_secs(1_735_689_600);
    for (time, now, cutoff) in [
        (UNIX_EPOCH, "1970-01-01T00:00:00Z", "1970-01-01T00:00:00Z"),
        (new_year, "2025-01-01T00:00:00Z", "2024-12-25T00:00:00Z"),
        (UNIX_EPOCH + Duration::from_secs(1_709_251_199), "2024-02-29T23:59:59Z", "2024-02-22T23:59:59Z"),
        (UNIX_EPOCH + Duration::from_secs(951_868_800), "2000-03-01T00:00:00Z", "2000-02-23T00:00:00Z"),
        (new_year + Duration::from_millis(900), "2025-01-01T00:00:00Z", "2024-12-25T00:00:00Z"),
        (UNIX_EPOCH - Duration::from_secs(10), "1970-01-01T00:00:00Z", "1970-01-01T00:00:00Z"),
    ] {
        assert_eq!(build_times(time), (now.into(), cutoff.into()), "{time:?}");
    }
}

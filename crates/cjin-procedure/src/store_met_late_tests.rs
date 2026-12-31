// codechi:test zut
use crate::store_met_late::store_met_late;
use std::time::{Duration, Instant};

#[test]
fn store_met_late_by_the_end() {
    let start = Instant::now();
    let second = |s| start + Duration::from_secs(s);
    for (case, end, met) in [
        ("met before the end", Some(second(8)), None),
        ("met at the end", Some(second(7)), Some(second(7))),
        ("met after the end", Some(second(6)), Some(second(7))),
        ("no end", None, None),
    ] {
        assert_eq!(store_met_late(Duration::from_secs(7), Duration::from_secs(10), second(10), end), met, "{case}");
    }
}

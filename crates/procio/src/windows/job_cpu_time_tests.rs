use std::time::Duration;

use crate::windows::job_cpu_time::job_cpu_time;

#[test]
fn job_cpu_time_adds_the_totals_in_100_ns_units() {
    for (name, user, kernel, expected) in [
        ("nothing used is zero", 0, 0, Some(Duration::ZERO)),
        ("one second user and half a second kernel", 10_000_000, 5_000_000, Some(Duration::from_millis(1_500))),
        ("one unit is 100 ns", 1, 0, Some(Duration::from_nanos(100))),
        ("kernel alone counts", 0, 3, Some(Duration::from_nanos(300))),
        ("a negative user total is no reading", -1, 0, None),
        ("a negative kernel total is no reading", 0, -1, None),
        ("a sum past i64 is no reading", i64::MAX, i64::MAX, None),
        ("the largest sum is read", i64::MAX, 0, Some(Duration::new(922_337_203_685, 477_580_700))),
    ] {
        assert_eq!(job_cpu_time(user, kernel), expected, "{name}");
    }
}

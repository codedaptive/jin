//! `job_cpu_time`: a job's total CPU time from its accounting's user and kernel totals.

use std::time::Duration;

/// Windows counts job times in 100-nanosecond units.
const UNITS_PER_SECOND: u64 = 10_000_000;
const NANOS_PER_UNIT: u64 = 100;

/// `total_user` plus `total_kernel`, both in 100 ns units, as a duration. `None` when either is negative (a
/// corrupt reading, never a real one) or their sum overflows an `i64`.
pub(crate) fn job_cpu_time(total_user: i64, total_kernel: i64) -> Option<Duration> {
    if total_user < 0 || total_kernel < 0 {
        return None;
    }
    let units = u64::try_from(total_user.checked_add(total_kernel)?).ok()?;
    // The remainder is under 10^7 units, so its nanoseconds are under 10^9 and fit a `u32`.
    Some(Duration::new(units / UNITS_PER_SECOND, ((units % UNITS_PER_SECOND) * NANOS_PER_UNIT) as u32))
}

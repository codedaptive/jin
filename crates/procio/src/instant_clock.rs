#[cfg(unix)]
pub(crate) fn instant_ns() -> u64 {
    #[cfg(target_vendor = "apple")]
    let clock = libc::CLOCK_UPTIME_RAW;
    #[cfg(not(target_vendor = "apple"))]
    let clock = libc::CLOCK_MONOTONIC;
    crate::stop_clock::clock_ns(clock)
}

#[cfg(windows)]
pub(crate) fn instant_ns() -> u64 {
    crate::stop_clock::now_ns()
}

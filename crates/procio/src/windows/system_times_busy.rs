pub(crate) fn system_times_busy(idle: u64, kernel: u64, user: u64) -> Option<u64> {
    kernel.checked_sub(idle)?.checked_add(user)
}

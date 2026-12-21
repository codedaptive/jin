#[cfg(any(unix, test))]
pub(crate) fn fd_limit(open_max: i64) -> i32 {
    if open_max <= 0 {
        return 65_536;
    }
    open_max.min(1 << 20) as i32
}

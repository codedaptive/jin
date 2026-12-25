const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;

pub(crate) fn filetime_nanos(filetime: u64) -> u128 {
    u128::from(filetime.saturating_sub(UNIX_EPOCH_FILETIME)) * 100
}

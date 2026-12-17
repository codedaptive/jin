#[cfg(unix)]
pub fn arg_max() -> usize {
    // SAFETY: sysconf reads a system limit and has no preconditions.
    let limit = unsafe { libc::sysconf(libc::_SC_ARG_MAX) };
    usize::try_from(limit).ok().filter(|&limit| limit > 0).unwrap_or(131_072)
}

#[cfg(not(unix))]
pub fn arg_max() -> usize {
    32_767
}

#[cfg(test)]
#[path = "arg_max_tests.rs"]
mod tests;

pub(crate) fn gone(pid: u32) -> bool {
    // SAFETY: kill takes only values, and signal 0 checks the process without signalling it.
    let sent = unsafe { libc::kill(pid as i32, 0) };
    sent == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

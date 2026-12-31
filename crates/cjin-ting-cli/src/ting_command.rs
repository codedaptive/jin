use std::path::Path;
use std::process::Command;

pub(crate) fn ting_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    cjin_runner::own_group(&mut command);
    #[cfg(target_vendor = "apple")]
    let descriptors = crate::open_fds::open_fds();
    #[cfg(unix)]
    // SAFETY: sysconf runs in the parent; the hook calls only async-signal-safe syscalls and allocates nothing.
    unsafe {
        use std::os::unix::process::CommandExt;

        let limit = crate::fd_limit::fd_limit(libc::sysconf(libc::_SC_OPEN_MAX) as i64);
        command.pre_exec(move || {
            #[cfg(target_os = "linux")]
            if libc::syscall(
                libc::SYS_close_range,
                3 as libc::c_uint,
                libc::c_uint::MAX,
                libc::CLOSE_RANGE_CLOEXEC,
            ) == 0 {
                return Ok(());
            }
            #[cfg(target_vendor = "apple")]
            if let Some(fds) = &descriptors {
                fds.iter().copied().for_each(mark_cloexec);
                return Ok(());
            }
            (3..limit).for_each(mark_cloexec);
            Ok(())
        });
    }
    command
}

#[cfg(unix)]
fn mark_cloexec(fd: i32) {
    // SAFETY: both fcntl operations take integer arguments and reject closed descriptors.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        if flags >= 0 && flags & libc::FD_CLOEXEC == 0 {
            libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
        }
    }
}

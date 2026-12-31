use libc::{proc_fdinfo, proc_pidinfo, PROC_PIDLISTFDS};

pub(crate) fn open_fds() -> Option<Vec<i32>> {
    // SAFETY: getpid takes no arguments; a null buffer with zero size requests the byte count.
    let pid = unsafe { libc::getpid() };
    // SAFETY: the size query writes no data.
    let needed = unsafe { proc_pidinfo(pid, PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    if needed <= 0 {
        return None;
    }
    let slots = usize::try_from(needed).ok()? / size_of::<proc_fdinfo>() + 32;
    let size = i32::try_from(slots * size_of::<proc_fdinfo>()).ok()?;
    let mut entries = vec![proc_fdinfo { proc_fd: -1, proc_fdtype: 0 }; slots];
    // SAFETY: entries has size writable bytes aligned for proc_fdinfo.
    let n = unsafe { proc_pidinfo(pid, PROC_PIDLISTFDS, 0, entries.as_mut_ptr().cast(), size) };
    if n <= 0 || n >= size {
        return None;
    }
    entries.truncate(usize::try_from(n).ok()? / size_of::<proc_fdinfo>());
    Some(entries.into_iter().map(|entry| entry.proc_fd).filter(|&fd| fd >= 3).collect())
}

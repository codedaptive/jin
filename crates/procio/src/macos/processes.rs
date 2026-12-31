//! Inspect a run directly when ps cannot supply its process table.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Check the root without reaping it so its group id stays reserved during cleanup.
pub(crate) fn ended(root: u32) -> Option<bool> {
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
    let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    // SAFETY: waitid writes a complete siginfo_t or leaves the zero pid when the child is running.
    let rc = unsafe { libc::waitid(libc::P_PID, root, info.as_mut_ptr(), flags) };
    (rc == 0).then(|| unsafe { info.assume_init() }.si_pid == root as i32)
}

/// Read the birth time and parent of a process that has not yet exited.
pub(crate) fn live(pid: u32) -> Option<(SystemTime, u32)> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the kernel writes at most size bytes. Only a complete reply is read.
    let n = unsafe { libc::proc_pidinfo(pid as i32, libc::PROC_PIDTBSDINFO, 0, info.as_mut_ptr().cast(), size) };
    if n != size {
        return None;
    }
    // SAFETY: proc_pidinfo initialized the complete proc_bsdinfo above.
    let info = unsafe { info.assume_init() };
    let born = UNIX_EPOCH + Duration::from_secs(info.pbi_start_tvsec) + Duration::from_micros(info.pbi_start_tvusec);
    (info.pbi_status != libc::SZOMB).then_some((born, info.pbi_ppid))
}

/// Enumerate only the unreaped root's group when the system process table is unavailable.
pub(crate) fn group(root: u32) -> Vec<u32> {
    let mut pids = vec![0u32; 32];
    loop {
        let size = std::mem::size_of_val(pids.as_slice()) as i32;
        // SAFETY: pids has room for size bytes of process ids.
        let n = unsafe { libc::proc_listpgrppids(root as i32, pids.as_mut_ptr().cast(), size) };
        if n < pids.len() as i32 {
            pids.truncate(n.max(0) as usize);
            pids.retain(|&pid| pid > 1 && pid != root && live(pid).is_some());
            return pids;
        }
        pids.resize(pids.len() * 2, 0);
    }
}

/// Check the root without reaping it so its group id stays reserved during cleanup.
pub(crate) fn ended(root: u32) -> Option<bool> {
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
    let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    // SAFETY: waitid writes a complete siginfo_t or leaves the zero pid when the child is running.
    let rc = unsafe { libc::waitid(libc::P_PID, root, info.as_mut_ptr(), flags) };
    (rc == 0).then(|| unsafe { info.assume_init() }.si_pid == root as i32)
}

pub(crate) fn group(root: u32) -> Vec<u32> {
    let mut pids = vec![0u32; 32];
    loop {
        let size = std::mem::size_of_val(pids.as_slice()) as i32;
        // SAFETY: pids has room for size bytes of process ids.
        let n = unsafe { libc::proc_listpgrppids(root as i32, pids.as_mut_ptr().cast(), size) };
        if n < pids.len() as i32 {
            pids.truncate(n.max(0) as usize);
            pids.retain(|&pid| pid > 1 && pid != root && crate::read_live_process(pid).is_some());
            return pids;
        }
        pids.resize(pids.len() * 2, 0);
    }
}

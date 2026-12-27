use std::ffi::c_void;
use std::fs;
use std::io;
use std::process::Child;
use std::ptr::null_mut;
use std::time::Instant;

use super::sys::{
    ptrace, waitid, SigInfo, CLD_DUMPED, CLD_EXITED, CLD_KILLED, PTRACE_DETACH, P_PID, WALL,
    WEXITED, WNOHANG, WNOWAIT, WSTOPPED,
};
use crate::watched::Watched;
use crate::RunSpec;

pub(crate) fn hand_off_unread(spec: &RunSpec, child: &mut Child, start: Instant) -> Watched {
    if let Ok(pid) = i32::try_from(child.id()) {
        match traced_here(pid) {
            Some(true) => detach(pid, true),
            None => detach(pid, false),
            Some(false) => {}
        }
    }
    crate::watch_run::watch_run(spec, child, start, &|| vec![])
}

fn traced_here(pid: i32) -> Option<bool> {
    let thread = fs::read_link("/proc/thread-self").ok()?;
    let tid = thread.file_name()?.to_str()?;
    let status = fs::read(format!("/proc/{pid}/status")).ok()?;
    Some(String::from_utf8_lossy(&status)
        .lines()
        .find_map(|line| line.strip_prefix("TracerPid:"))
        .is_some_and(|tracer| tracer.trim() == tid))
}

pub(super) fn detach(pid: i32, block: bool) {
    let mut options = WEXITED | WSTOPPED | WNOWAIT | WALL;
    if !block {
        options |= WNOHANG;
    }
    let code = loop {
        let mut info = SigInfo::default();
        // SAFETY: info is a writable 128-byte Linux siginfo_t buffer for the duration of waitid.
        if unsafe { waitid(P_PID, pid.unsigned_abs(), &mut info, options) } == 0 {
            break info.code;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            break 0;
        }
    };
    if matches!(code, CLD_EXITED | CLD_KILLED | CLD_DUMPED) {
        return;
    }
    // SAFETY: PTRACE_DETACH takes the child's pid, an unused address and a null data argument for no signal.
    unsafe { ptrace(PTRACE_DETACH, pid, null_mut::<c_void>(), null_mut::<c_void>()) };
}

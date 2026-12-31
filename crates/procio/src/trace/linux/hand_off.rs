use std::ffi::c_void;
use std::io;
use std::ptr::null_mut;
use std::time::Duration;

use super::hand_off_wait::hand_off_wait;
use super::shown::Shown;
use super::sys::{
    ptrace, waitid, SigInfo, CLD_DUMPED, CLD_EXITED, CLD_KILLED, PTRACE_DETACH, P_PID, WALL,
    WEXITED, WNOHANG, WNOWAIT, WSTOPPED,
};

const UNREAD_STOP_WAIT: Duration = Duration::from_secs(2);

pub(super) fn hand_off(pid: i32, traced: Option<bool>) {
    hand_off_wait(traced, UNREAD_STOP_WAIT, |block| peek(pid, block), || detach(pid));
}

fn peek(pid: i32, block: bool) -> io::Result<Shown> {
    let mut options = WEXITED | WSTOPPED | WNOWAIT | WALL;
    if !block {
        options |= WNOHANG;
    }
    let mut info = SigInfo::default();
    // SAFETY: info is a writable 128-byte Linux siginfo_t buffer for the duration of waitid.
    if unsafe { waitid(P_PID, pid.unsigned_abs(), &mut info, options) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(match info.code {
        CLD_EXITED | CLD_KILLED | CLD_DUMPED => Shown::Ended,
        0 => Shown::Nothing,
        _ => Shown::Stopped,
    })
}

fn detach(pid: i32) {
    // SAFETY: PTRACE_DETACH takes the child's pid, an unused address and a null data argument for no signal.
    unsafe { ptrace(PTRACE_DETACH, pid, null_mut::<c_void>(), null_mut::<c_void>()) };
}

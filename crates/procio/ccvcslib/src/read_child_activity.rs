//! Reading what a running process is doing, for `wait_bounded`.
//!
//! Uses `unsafe` on macOS only, for libc's `proc_pidinfo` and the buffer it fills, since std has no way to
//! read another process's usage or scheduling state before it exits.

use super::ChildActivity;

/// The activity of process `pid` now. None when the process cannot be read: it is gone, or (on macOS) it has
/// exited and is not yet reaped, or the kernel will not describe it at the moment (seen on macOS, under a
/// heavy load, for a git child that `try_wait` reported running for 5 s). A platform with no reading
/// (anything but macOS and Linux) reports every process as idle with no CPU used, so a caller never mistakes
/// it for working.
pub(crate) fn read_child_activity(pid: u32) -> Option<ChildActivity> {
    read(i32::try_from(pid).ok()?)
}

/// `proc_pidinfo(PROC_PIDTASKINFO)`: the task's CPU totals and how many of its threads are running, which
/// mach counts as running whether on a CPU or waiting in the run queue for one.
#[cfg(target_vendor = "apple")]
fn read(pid: i32) -> Option<ChildActivity> {
    let mut info = std::mem::MaybeUninit::<libc::proc_taskinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_taskinfo>();
    // SAFETY: `info` is a writable buffer of `size` bytes, as the call is told, and lives across it.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast::<libc::c_void>(),
            i32::try_from(size).ok()?,
        )
    };
    if usize::try_from(written).ok()? < size {
        return None;
    }
    // SAFETY: the call wrote the whole buffer (and zeroed() already made every byte valid).
    let info = unsafe { info.assume_init() };
    Some(ChildActivity {
        cpu: info.pti_total_user.saturating_add(info.pti_total_system),
        runnable: info.pti_numrunning > 0,
    })
}

/// `/proc/<pid>/stat`: the state is the first field after the command name, utime and stime the 12th and 13th.
/// The name is in parentheses and may itself hold spaces or parentheses, so the fields start after the last
/// `)`. State `R` is running or ready to run.
#[cfg(target_os = "linux")]
fn read(pid: i32) -> Option<ChildActivity> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields: Vec<&str> = stat
        .get(stat.rfind(')')? + 1..)?
        .split_whitespace()
        .collect();
    let user: u64 = fields.get(11)?.parse().ok()?;
    let system: u64 = fields.get(12)?.parse().ok()?;
    Some(ChildActivity {
        cpu: user.saturating_add(system),
        runnable: *fields.first()? == "R",
    })
}

#[cfg(not(any(target_vendor = "apple", target_os = "linux")))]
fn read(_pid: i32) -> Option<ChildActivity> {
    Some(ChildActivity {
        cpu: 0,
        runnable: false,
    })
}

//! The calling thread's CPU time (user + system), which V-1 takes around its timed span: unlike wall time it does not
//! count the time the thread waits for a CPU, and unlike the process's CPU time it leaves out the other tests the
//! binary runs beside V-1. Uses `unsafe` for one system call, since the standard library has no per-thread CPU clock:
//! on unix `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, on Windows `GetThreadTimes`. `GetThreadTimes` advances in clock
//! ticks (about 15.6 ms), so on Windows the measure is coarse.

use std::time::Duration;

/// The calling thread's CPU time so far. Panics when the clock cannot be read: a validation test that cannot measure
/// must not pass.
#[cfg(unix)]
pub fn thread_cpu() -> Duration {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `ts` is a valid, writable timespec that lives across the call; clock_gettime writes only into it.
    let status = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    if status != 0 {
        panic!("clock_gettime(CLOCK_THREAD_CPUTIME_ID) failed: {}", std::io::Error::last_os_error());
    }
    Duration::new(u64::try_from(ts.tv_sec).unwrap(), u32::try_from(ts.tv_nsec).unwrap())
}

/// The calling thread's CPU time so far. Panics when the times cannot be read: a validation test that cannot measure
/// must not pass.
#[cfg(windows)]
pub fn thread_cpu() -> Duration {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};

    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut creation, mut exit, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: `GetCurrentThread` returns a pseudo handle that needs no closing; the four pointers describe FILETIMEs
    // that live across the call, and the call writes only into them.
    if unsafe { GetThreadTimes(GetCurrentThread(), &mut creation, &mut exit, &mut kernel, &mut user) } == 0 {
        panic!("GetThreadTimes failed: {}", std::io::Error::last_os_error());
    }
    // A FILETIME counts 100 ns units.
    let units = |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    Duration::from_nanos((units(kernel) + units(user)) * 100)
}

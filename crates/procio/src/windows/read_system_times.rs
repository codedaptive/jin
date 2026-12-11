use std::time::Duration;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Threading::{GetActiveProcessorCount, GetSystemTimes, ALL_PROCESSOR_GROUPS};

use crate::machine_cpu::MachineCpu;
use crate::windows::system_times_busy::system_times_busy;

const TICK: Duration = Duration::from_nanos(100);

pub(crate) fn read_system_times() -> Option<MachineCpu> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: each pointer is a live, writable FILETIME owned by this frame.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    // SAFETY: GetActiveProcessorCount takes a group number by value and touches no memory of ours.
    let processors = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) };
    if processors == 0 {
        return None;
    }
    Some(MachineCpu {
        counters: vec![system_times_busy(units(idle), units(kernel), units(user))?],
        wraps_at: None,
        tick: TICK,
        processors,
    })
}

fn units(time: FILETIME) -> u64 {
    u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime)
}

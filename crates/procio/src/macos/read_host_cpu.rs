use std::thread::available_parallelism;

use crate::machine_cpu::MachineCpu;
use crate::macos::host_cpu_counters::host_cpu_counters;

const HOST_CPU_LOAD_INFO: i32 = 3;
const HOST_CPU_LOAD_INFO_COUNT: u32 = 4;
const KERN_SUCCESS: i32 = 0;

extern "C" {
    static mach_task_self_: u32;
    fn mach_host_self() -> u32;
    fn host_statistics(host: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
    fn mach_port_deallocate(task: u32, name: u32) -> i32;
}

pub(crate) fn read_host_cpu() -> Option<MachineCpu> {
    let processors = u32::try_from(available_parallelism().ok()?.get()).ok()?;
    let mut ticks = [0u32; 4];
    let mut count = HOST_CPU_LOAD_INFO_COUNT;
    // SAFETY: `info` points at `ticks`, four 32-bit integers, and `count` says four, so host_statistics writes
    // inside it; the host port mach_host_self returned is released once with the task's own port.
    let read = unsafe {
        let host = mach_host_self();
        let read = host_statistics(host, HOST_CPU_LOAD_INFO, ticks.as_mut_ptr().cast::<i32>(), &mut count);
        mach_port_deallocate(mach_task_self_, host);
        read
    };
    (read == KERN_SUCCESS && count == HOST_CPU_LOAD_INFO_COUNT).then(|| host_cpu_counters(ticks, processors))
}

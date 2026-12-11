use std::time::Duration;

use crate::machine_cpu::MachineCpu;

const TICK: Duration = Duration::from_millis(10);
const WRAPS_AT: u64 = 1 << 32;

pub(crate) fn host_cpu_counters(ticks: [u32; 4], processors: u32) -> MachineCpu {
    let [user, system, _idle, nice] = ticks;
    MachineCpu {
        counters: vec![u64::from(user), u64::from(system), u64::from(nice)],
        wraps_at: Some(WRAPS_AT),
        tick: TICK,
        processors,
    }
}

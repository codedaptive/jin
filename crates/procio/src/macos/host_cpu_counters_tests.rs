use std::time::Duration;

use crate::machine_cpu::MachineCpu;
use crate::macos::host_cpu_counters::host_cpu_counters;

#[test]
fn host_cpu_counters_keeps_user_system_and_nice() {
    let cases = [
        ("idle left out", [100, 50, 9_999, 7], 8, vec![100, 50, 7]),
        ("the largest u32 reading", [u32::MAX, 0, 1, 1], 1, vec![4_294_967_295, 0, 1]),
    ];
    for (name, ticks, processors, counters) in cases {
        let expected =
            MachineCpu { counters, wraps_at: Some(4_294_967_296), tick: Duration::from_millis(10), processors };
        assert_eq!(host_cpu_counters(ticks, processors), expected, "{name}");
    }
}

use std::time::Duration;

use crate::machine_busy_between::machine_busy_between;
use crate::machine_cpu::MachineCpu;

fn cpu(counters: &[u64], wraps_at: Option<u64>, tick: Duration, processors: u32) -> MachineCpu {
    MachineCpu { counters: counters.to_vec(), wraps_at, tick, processors }
}

#[test]
fn machine_busy_between_sums_each_counter_delta_in_ticks() {
    let ten_ms = Duration::from_millis(10);
    let hundred_ns = Duration::from_nanos(100);
    let wraps = Some(1u64 << 32);
    let cases = [
        ("one counter at 10 ms", cpu(&[100], None, ten_ms, 4), cpu(&[350], None, ten_ms, 4), Some(Duration::from_millis(2_500))),
        ("nothing moved", cpu(&[7], None, ten_ms, 4), cpu(&[7], None, ten_ms, 4), Some(Duration::ZERO)),
        ("three macOS counters", cpu(&[100, 50, 0], wraps, ten_ms, 8), cpu(&[300, 150, 10], wraps, ten_ms, 8), Some(Duration::from_millis(3_100))),
        ("a macOS counter wraps", cpu(&[0xFFFF_FFF0], wraps, ten_ms, 8), cpu(&[0x10], wraps, ten_ms, 8), Some(Duration::from_millis(320))),
        ("100 ns ticks", cpu(&[0], None, hundred_ns, 2), cpu(&[15_000_000], None, hundred_ns, 2), Some(Duration::from_millis(1_500))),
        ("ticks past u32", cpu(&[0], None, hundred_ns, 2), cpu(&[10_000_000_000], None, hundred_ns, 2), Some(Duration::from_secs(1_000))),
        ("a decrease without wraps_at", cpu(&[500], None, ten_ms, 4), cpu(&[400], None, ten_ms, 4), None),
        ("counter count differs", cpu(&[1, 2], None, ten_ms, 4), cpu(&[3], None, ten_ms, 4), None),
        ("tick differs", cpu(&[1], None, ten_ms, 4), cpu(&[3], None, hundred_ns, 4), None),
        ("wraps_at differs", cpu(&[1], None, ten_ms, 4), cpu(&[3], wraps, ten_ms, 4), None),
        ("processors differ", cpu(&[1], None, ten_ms, 4), cpu(&[3], None, ten_ms, 8), None),
        ("tick sum overflows", cpu(&[0, 0], None, ten_ms, 4), cpu(&[u64::MAX, 1], None, ten_ms, 4), None),
    ];
    for (name, before, after, expected) in cases {
        assert_eq!(machine_busy_between(&before, &after), expected, "{name}");
    }
}

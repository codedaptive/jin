use std::time::Duration;

use crate::linux::parse_stat_cpu::parse_stat_cpu;
use crate::machine_cpu::MachineCpu;

const PROC_STAT: &str = "cpu  10132153 290696 3084719 46828483 16683 0 25195 0 175628 0
cpu0 1393280 32966 572056 13343292 6130 0 17875 0 23933 0
cpu1 1335972 13987 513843 13417812 2954 0 1474 0 29386 0
cpu2 1339240 28134 576330 13387421 4187 0 3216 0 31212 0
cpu3 1293845 29861 552901 13429010 3412 0 2630 0 28497 0
intr 114930548 113199788 3 0 5 263 0 4 0 1 0 0 0
ctxt 1990473561
btime 1062191376
processes 2915
procs_running 1
procs_blocked 0
";

fn linux_cpu(busy: u64, processors: u32) -> Option<MachineCpu> {
    Some(MachineCpu { counters: vec![busy], wraps_at: None, tick: Duration::from_millis(10), processors })
}

#[test]
fn parse_stat_cpu_reads_the_aggregate_busy_ticks_and_the_processors() {
    let cases = [
        ("a real-shaped /proc/stat", PROC_STAT, linux_cpu(13_532_763, 4)),
        ("a short cpu line of four fields", "cpu 100 20 30 4000\ncpu0 100 20 30 4000\n", linux_cpu(150, 1)),
        ("idle, iowait, guest and guest_nice left out", "cpu 1 2 3 4 5 6 7 8 900 9000\ncpu0 1 2 3 4 5 6 7 8 900 9000\n", linux_cpu(27, 1)),
        ("a cpu-prefixed word that is no processor", "cpu 1 2 3 4\ncpu0 1 2 3 4\ncpufreq 1 2 3 4\n", linux_cpu(6, 1)),
        ("no aggregate line", "cpu0 1 2 3 4\nintr 1\n", None),
        ("no processor lines", "cpu 1 2 3 4\nintr 1\n", None),
        ("three fields", "cpu 1 2 3\ncpu0 1 2 3\n", None),
        ("garbage fields", "cpu a b c d\ncpu0 1 2 3 4\n", None),
        ("empty", "", None),
    ];
    for (name, text, expected) in cases {
        assert_eq!(parse_stat_cpu(text), expected, "{name}");
    }
}

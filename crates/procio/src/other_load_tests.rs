use std::time::Duration;

use crate::machine_cpu::MachineCpu;
use crate::other_load::other_load;

fn cpu(busy_ticks: u64, processors: u32) -> MachineCpu {
    MachineCpu { counters: vec![busy_ticks], wraps_at: None, tick: Duration::from_millis(10), processors }
}

#[test]
fn other_load_is_the_share_of_the_machine_others_kept_busy() {
    let secs = Duration::from_secs;
    let cases = [
        ("busy 4 s, the run's tree 2 s, wall 1 s, 4 processors", Some(cpu(0, 4)), Some(cpu(400, 4)), Some(secs(2)), secs(1), Some(0.5)),
        ("busy 1 s, no tree CPU, wall 2 s, 2 processors", Some(cpu(100, 2)), Some(cpu(200, 2)), Some(Duration::ZERO), secs(2), Some(0.25)),
        ("above the whole machine clamps to 1", Some(cpu(0, 4)), Some(cpu(1_000, 4)), Some(Duration::ZERO), secs(1), Some(1.0)),
        ("tree above busy clamps to 0", Some(cpu(0, 4)), Some(cpu(100, 4)), Some(secs(3)), secs(1), Some(0.0)),
        ("no sample before", None, Some(cpu(400, 4)), Some(secs(2)), secs(1), None),
        ("no sample after", Some(cpu(0, 4)), None, Some(secs(2)), secs(1), None),
        ("no tree CPU", Some(cpu(0, 4)), Some(cpu(400, 4)), None, secs(1), None),
        ("zero wall", Some(cpu(0, 4)), Some(cpu(400, 4)), Some(secs(2)), Duration::ZERO, None),
        ("zero processors", Some(cpu(0, 0)), Some(cpu(400, 0)), Some(secs(2)), secs(1), None),
        ("busy unreadable", Some(cpu(400, 4)), Some(cpu(0, 4)), Some(secs(2)), secs(1), None),
    ];
    for (name, before, after, tree, wall, expected) in cases {
        assert_eq!(other_load(before.as_ref(), after.as_ref(), tree, wall), expected, "{name}");
    }
}

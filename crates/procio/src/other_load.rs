use std::time::Duration;

use crate::machine_busy_between::machine_busy_between;
use crate::machine_cpu::MachineCpu;

pub(crate) fn other_load(
    before: Option<&MachineCpu>,
    after: Option<&MachineCpu>,
    tree: Option<Duration>,
    wall: Duration,
) -> Option<f64> {
    let (before, after, tree) = (before?, after?, tree?);
    if wall.is_zero() || before.processors == 0 {
        return None;
    }
    let other = machine_busy_between(before, after)?.saturating_sub(tree);
    Some((other.as_secs_f64() / (wall.as_secs_f64() * f64::from(before.processors))).clamp(0.0, 1.0))
}

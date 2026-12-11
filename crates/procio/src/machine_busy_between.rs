use std::time::Duration;

use crate::machine_cpu::MachineCpu;

const NANOS_PER_SECOND: u128 = 1_000_000_000;

pub(crate) fn machine_busy_between(before: &MachineCpu, after: &MachineCpu) -> Option<Duration> {
    if before.counters.len() != after.counters.len()
        || before.tick != after.tick
        || before.wraps_at != after.wraps_at
        || before.processors != after.processors
    {
        return None;
    }
    let ticks = before
        .counters
        .iter()
        .zip(&after.counters)
        .try_fold(0u64, |sum, (&from, &to)| sum.checked_add(counter_delta(from, to, before.wraps_at)?))?;
    let nanos = before.tick.as_nanos().checked_mul(u128::from(ticks))?;
    Some(Duration::new(
        u64::try_from(nanos / NANOS_PER_SECOND).ok()?,
        u32::try_from(nanos % NANOS_PER_SECOND).ok()?,
    ))
}

fn counter_delta(from: u64, to: u64, wraps_at: Option<u64>) -> Option<u64> {
    let Some(modulus) = wraps_at else {
        return to.checked_sub(from);
    };
    let delta = (u128::from(to) + u128::from(modulus)).checked_sub(u128::from(from))?;
    u64::try_from(delta.checked_rem(u128::from(modulus))?).ok()
}

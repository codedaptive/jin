/// Whether something made at `at_ms` is older than `max_age_ms` at `now_ms`, all in ms since the Unix epoch: true
/// only when it is strictly older. Evidence outlives cleanup (spec s7), so only what is proven old goes: 0 is no
/// time, and a time after now is not proven old, so both are kept.
pub(super) fn old_enough(at_ms: u64, now_ms: u64, max_age_ms: u64) -> bool {
    at_ms != 0 && at_ms <= now_ms && now_ms - at_ms > max_age_ms
}

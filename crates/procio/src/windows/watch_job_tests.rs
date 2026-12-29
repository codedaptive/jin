use std::cell::Cell;
use std::time::{Duration, Instant};

use super::watch_until_end;
use crate::StopCause::Told;
use crate::stop_due_at::stop_due_at;

#[test]
fn root_exit_keeps_its_status_and_observation_while_descendants_finish() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let signal = Some(at(500));
    for (name, first_poll, exit, limit, second, kill, cause) in [
        ("before onset", 0, 0, None, None, 0, None),
        ("at onset", 500, 500, None, None, 2500, Some(Told)),
        ("before first sample", 1000, 1000, None, None, 2500, Some(Told)),
        ("held stop", 500, 1000, None, None, 2500, Some(Told)),
        ("limit", 500, 1000, Some(1500), None, 1500, Some(Told)),
        ("second stop", 500, 1000, None, Some(1500), 1500, Some(Told)),
        ("grace spent", 2500, 2500, None, None, 2500, Some(Told)),
    ] {
        let now = Cell::new(first_poll);
        let result = watch_until_end(
            || (now.get() == exit).then_some(7),
            || {
                assert_eq!(now.get(), 500, "{name}: sampled after exit");
                (Some(Told), false)
            },
            limit.map(at),
            || at(now.get()),
            || signal,
            || {
                let again = second.is_some_and(|ms| ms <= now.get());
                stop_due_at(1 + u8::from(again), 500_000_000, now.get() * 1_000_000)
            },
            || {
                assert!(now.get() < kill, "{name}: waited past deadline");
                now.set(now.get() + 500);
            },
        );
        assert_eq!(result, (Some(7), cause, at(exit), signal), "{name}");
        assert_eq!(now.get(), kill, "{name}");
    }
}

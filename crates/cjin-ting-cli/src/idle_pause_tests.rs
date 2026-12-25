// codechi:test zut
use crate::{idle_clock::IdleClock, idle_pause::idle_pause};
use std::time::{Duration, Instant};

#[test]
fn idle_pause_answers() {
    let base = Instant::now();
    let at = |secs| base + Duration::from_secs(secs);
    let five = Duration::from_secs(5);
    let one = Duration::from_secs(1);
    let cases = [
        ("no catch-up", five, None, false, at(1), Some(at(60)), None),
        ("work seen", five, Some(base), true, at(1), Some(at(60)), None),
        ("no work at 1 s", five, Some(base), false, at(1), Some(at(60)), Some(at(60))),
        ("no work at 1 s, no bound", five, Some(base), false, at(1), None, Some(at(5))),
        ("no work at 5 s", five, Some(base), false, at(5), Some(at(60)), None),
        ("no work at 7 s", five, Some(base), false, at(7), Some(at(60)), None),
        ("bound passed", five, Some(base), false, at(3), Some(at(2)), None),
        ("at the bound", five, Some(base), false, at(2), Some(at(2)), None),
        ("1 s floor, no work at 0 s, no bound", one, Some(base), false, at(0), None, Some(at(1))),
        ("1 s floor, no work at 2 s", one, Some(base), false, at(2), Some(at(60)), None),
    ];
    let mut failures = Vec::new();
    for (name, floor, asked, work_seen, now, until, expected) in cases {
        let actual = idle_pause(IdleClock { asked, work_seen }, floor, now, until);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// codechi:test zut
use crate::stop_first::stop_first;
use std::time::{Duration, Instant};

#[test]
fn stop_first_only_when_the_stop_is_strictly_before_every_end() {
    let t = Instant::now();
    let t1 = t + Duration::from_secs(1);
    let t2 = t + Duration::from_secs(2);
    let mut failures = Vec::new();
    for (name, stop, bound, own_end, expected) in [
        ("no stop moment", None, Some(t), Some(t1), true),
        ("no ends", Some(t), None, None, true),
        ("before both", Some(t), Some(t1), Some(t2), true),
        ("stop at the bound, own end later", Some(t), Some(t), Some(t1), false),
        ("stop after the bound", Some(t1), Some(t), Some(t2), false),
        ("stop at the own end, bound later", Some(t), Some(t1), Some(t), false),
        ("own end before the stop, bound later", Some(t1), Some(t2), Some(t), false),
        ("three-way tie", Some(t), Some(t), Some(t), false),
        ("only a bound, stop before it", Some(t), Some(t1), None, true),
        ("only an own end, stop at it", Some(t), None, Some(t), false),
    ] {
        let actual = stop_first(stop, bound, own_end);
        if actual != expected {
            failures.push(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

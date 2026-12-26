// codechi:test zut
use crate::stop_kind_now::stop_kind_now;
use cjin_runner::StopKind::{Bound, Ended};

#[test]
fn stop_kind_now_answers() {
    let mut failures = Vec::new();
    for (stopped, ended_by, expected) in [
        (false, Some(Bound), None),
        (false, None, None),
        (true, Some(Bound), Some(Bound)),
        (true, None, Some(Ended)),
        (true, Some(Ended), Some(Ended)),
    ] {
        let actual = stop_kind_now(stopped, ended_by);
        if actual != expected { failures.push((stopped, ended_by, actual, expected)); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

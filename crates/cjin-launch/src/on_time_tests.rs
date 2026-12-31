// codechi:test zut
use super::on_time;
use cjin_runner::StopKind;
use std::time::{Duration, Instant};

#[test]
fn on_time_uses_the_selected_stop_instant() {
    let t0 = Instant::now();
    let at = |seconds| t0 + Duration::from_secs(seconds);
    let mut failed = Vec::new();
    for (label, met, stop, bound, stop_at, expected) in [
        ("before bound", 9, StopKind::Bound, Some(10), None, true),
        ("at bound", 10, StopKind::Bound, Some(10), None, false),
        ("after bound", 11, StopKind::Bound, Some(10), None, false),
        ("missing bound", 9, StopKind::Bound, None, None, false),
        ("before ended", 9, StopKind::Ended, None, Some(10), true),
        ("at ended", 10, StopKind::Ended, None, Some(10), false),
        ("missing refused", 9, StopKind::Refused, None, None, false),
        ("bound not stop", 9, StopKind::Bound, Some(10), Some(8), true),
        ("passed over", 9, StopKind::PassedOver, Some(10), Some(10), true),
        ("passed over without a stop instant", 9, StopKind::PassedOver, None, None, true),
    ] {
        let row = std::panic::catch_unwind(|| {
            assert_eq!(on_time(at(met), stop, bound.map(at), stop_at.map(at)), expected);
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

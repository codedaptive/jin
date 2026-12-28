// codechi:test zut
use super::bound::Bound;
use cjin_report::Report;
use cjin_runner::Budget;
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn fits() {
    for within in [None, Some(Duration::from_secs(3600))] {
        for (signal, expected) in [(STOPPED, false), (RUNNING, true)] {
            let bound = Bound::new(within, Instant::now()).with_stop(signal);
            assert_eq!(bound.fits(Duration::ZERO), expected, "fits {within:?} {expected}");
        }
    }
    let bound = Bound::new(Some(Duration::from_secs(20)), Instant::now()).with_stop(RUNNING);
    assert!(!bound.fits(Duration::from_secs(23)));
    let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
    bound.close(None, 1, 0, 0, &mut report);
    assert_eq!(report.exit, 4);
    assert!(report.refusal.unwrap().contains("held back the next run"));
}

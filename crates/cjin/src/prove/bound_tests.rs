use super::{bound::Bound, ProveArgs};
use cjin_report::Report;
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn fits_and_ready() {
    for within in [None, Some(Duration::from_secs(3600))] {
        for (signal, expected) in [(STOPPED, false), (RUNNING, true)] {
            let bound = Bound::new(within, Instant::now()).with_stop(signal);
            assert_eq!(bound.fits(Duration::ZERO), expected, "fits {within:?} {expected}");
            assert_eq!(bound.ready(Duration::ZERO), expected, "ready {within:?} {expected}");
        }
    }
}

#[test]
fn close() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    for (signal, launched, ended, initial, expected, stop_token) in [
        (STOPPED, 0, 0, 0, 5, Some("ended 0 runs")),
        (STOPPED, 1, 1, 5, 5, Some("ended 1 run")),
        (RUNNING, 0, 0, 5, 4, None),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        assert!(!bound.fits(Duration::ZERO));
        let mut report = Report { exit: initial, remaining: 1, ..Report::default() };
        bound.with_stop(signal).close(&args, launched, ended, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        let lines = report.findings.join("\n");
        if let Some(token) = stop_token {
            assert!(lines.contains(token), "{lines}");
        }
        assert_eq!(lines.contains("repeat: cjin prove --level zut --within 1s"), expected == 5, "{lines}");
    }
}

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
    for (signal, launched, ended, initial, call_fits, stop_text, remaining, total_unknown, expected, stop_token) in [
        (STOPPED, 0, 0, 0, true, false, 1, false, 5, Some("ended 0 runs")),
        (STOPPED, 1, 1, 5, true, false, 1, false, 5, Some("ended 1 run")),
        (RUNNING, 0, 0, 5, true, false, 1, false, 4, None),
        (RUNNING, 0, 0, 5, false, false, 1, false, 4, None),
        (RUNNING, 1, 1, 5, true, false, 1, false, 4, None),
        (RUNNING, 0, 0, 5, true, true, 1, false, 5, Some("ended 0 runs")),
        (STOPPED, 0, 0, 5, true, false, 0, true, 5, Some("ended 0 runs")),
        (STOPPED, 0, 0, 0, false, false, 0, false, 5, Some("ended 0 runs")),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        if call_fits {
            assert!(!bound.fits(Duration::ZERO));
        }
        let mut report = Report { exit: initial, remaining, total_unknown, ..Report::default() };
        if stop_text {
            report.findings.push(cjin_runner::told_to_stop("git rev-parse"));
        }
        bound.with_stop(signal).close(&args, launched, ended, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        if expected == 4 {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "launched={launched}: {refusal}");
            assert!(!refusal.starts_with("4:"));
            assert!(report.findings.is_empty());
        }
        let lines = report.findings.join("\n");
        if let Some(token) = stop_token {
            assert!(lines.contains(token), "{lines}");
        }
        if total_unknown {
            assert!(lines.contains("how many tests are left to run is not yet known; repeat: cjin prove --level zut --within 1s"), "{lines}");
            assert!(!lines.contains("0 tests"), "{lines}");
        }
        assert_eq!(lines.contains("repeat: cjin prove --level zut --within 1s"), expected == 5, "{lines}");
    }
}

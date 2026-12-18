use super::bound::Bound;
use super::ProveArgs;
use cjin_report::Report;
use std::time::{Duration, Instant};

#[test]
fn a_stop_prevents_preparation_and_launch_even_without_a_bound() {
    let cases: [(Option<Duration>, fn() -> bool, bool); 4] = [
        (None, || false, true),
        (None, || true, false),
        (Some(Duration::MAX), || false, true),
        (Some(Duration::MAX), || true, false),
    ];
    for (within, stopped, expected) in cases {
        let bound = Bound::new(within, Instant::now()).with_stop(stopped);
        assert_eq!(bound.fits(Duration::MAX), expected, "within={within:?}");
        assert_eq!(bound.ready(Duration::MAX), expected, "within={within:?}");
    }
}

#[test]
fn a_signal_repeats_even_when_the_bound_would_report_no_progress() {
    let args = ProveArgs::parse(&["--level".into(), "zut".into()]).unwrap();
    for (signal, launched, ended, expected) in [
        (true, 0, 0, 5), (true, 1, 1, 5), (false, 0, 0, 4),
    ] {
        let bound = Bound::new(Some(Duration::ZERO), Instant::now()).with_stop(|| false);
        assert!(!bound.ready(Duration::ZERO));
        let bound = bound.with_stop(if signal { || true } else { || false });
        let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
        bound.close(&args, launched, ended, &mut report);
        assert_eq!(report.exit, expected, "signal={signal} launched={launched}");
        assert_eq!(report.findings.iter().any(|s| s.contains("told to stop")), signal);
        assert_eq!(report.findings.iter().any(|s| s.contains("repeat: cjin prove --level zut")), signal);
    }
}

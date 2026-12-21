use super::{bound::Bound, ProveArgs};
use cjin_cases::ToolFault;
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
fn close_says_the_stop_before_the_store_line() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    let store = "store not ready, results not kept: the store is locked";
    for (case, signal, ended, initial, expected, said_stop) in [
        ("told to stop", STOPPED, 1, 5, 4, true),
        ("bound ended, no signal", RUNNING, 0, 5, 4, false),
        ("failed test and failed save", STOPPED, 1, 1, 1, true),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2)).with_stop(signal);
        let mut report = Report { exit: initial, remaining: 1, findings: vec![store.to_owned()], ..Report::default() };
        bound.close(&args, 1, ended, &mut report);
        let stop = report.findings.iter().position(|line| line.starts_with("cjin was told to stop:"));
        let saved = report.findings.iter().position(|line| line == store);
        assert_eq!(stop.is_some(), said_stop, "{case}: {:?}", report.findings);
        assert!(saved.is_some() && stop < saved, "{case}: {:?}", report.findings);
        if let Some(stop) = stop {
            assert!(report.findings[stop].ends_with("what finished is not kept."), "{case}: {:?}", report.findings);
        }
        assert!(!report.text().contains("saved"), "{case}: {}", report.text());
        let late = crate::exit_stop_line::exit_stop_line(bound.said, bound.failed, (bound.ended)());
        assert_eq!(late.is_some(), !said_stop, "{case}: a stop after close");
        assert!(late.is_none_or(|line| line.ends_with("what finished is not kept.")), "{case}: a stop after close");
        assert_eq!(report.exit, expected, "{case}");
        assert_eq!(report.faults, vec![ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, ccjin prune first")], "{case}");
        assert_eq!(report.text().lines().last(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first"), "{case}");
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["fault"], serde_json::json!({"reason": "store-not-ready", "slower_path": "The same command once the store is ready; if it stays slow, ccjin prune first"}), "{case}");
        assert_eq!(json["exit"], expected, "{case}");
        assert!(!report.findings.iter().any(|line| line.contains("repeat:")), "{case}: {:?}", report.findings);
    }
}

#[test]
fn close() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    for (signal, launched, ended, initial, stop_text, total_unknown, expected, stop_token, refusal_start) in [
        (STOPPED, 0, 0, 0, false, false, 5, Some("ended 1 run and"), None),
        (STOPPED, 1, 1, 5, false, false, 5, Some("ended 2 runs and"), None),
        (RUNNING, 0, 0, 5, false, false, 4, None, Some("the bound passed before the first test could be launched; 0 test runs started. --within 1 s left no time to launch a test: ")),
        (RUNNING, 1, 1, 5, false, false, 4, None, Some("--within 1 s: 1 test runs were started, but the bound stopped 1 tests")),
        (RUNNING, 0, 0, 5, true, false, 5, Some("ended 1 run and"), None),
        (STOPPED, 0, 0, 5, false, true, 5, Some("ended 1 run and"), None),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        assert!(!bound.fits(Duration::ZERO));
        let mut report = Report { exit: initial, remaining: usize::from(!total_unknown), total_unknown, ..Report::default() };
        if stop_text {
            report.findings.push(cjin_runner::told_to_stop("git rev-parse"));
        }
        let count: fn() -> u64 = if ended == 1 { || 2 } else { || 1 };
        bound.with_stop(signal).with_ended(count).close(&args, launched, ended, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        if expected == 4 {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "launched={launched}: {refusal}");
            assert!(!refusal.starts_with("4:"));
            assert!(report.findings.is_empty());
        }
        if let Some(start) = refusal_start {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(refusal.starts_with(start), "{refusal}");
        }
        if expected == 4 {
            assert!(!report.refusal.as_deref().unwrap_or_default().contains("Nothing was launched"));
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
